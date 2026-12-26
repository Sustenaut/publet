//! Bringing a replica of a domain up to date, without trusting the peer
//! (Sections 14.1.1, 14.3.1 and 14.4).
//!
//! A replica without the domain's genesis takes in the whole of it. One
//! that holds its history up to some generation asks for what came after.
//! Either way the history is replayed from its genesis, with the records held
//! before the ones that arrived, and nothing is stored unless:
//!
//! * no record has a signature that does not verify, or is unsigned after one
//!   that is signed, or is signed by a key that does not continue the last;
//! * each record follows the one before it, and the changes it states give
//!   the membership root it declares;
//! * the history passes through the root the domain's manifest names, whose
//!   identifier is the one asked for; and
//! * every member is held or arrived, and nothing arrived that the domain
//!   does not account for.
//!
//! So a peer that leaves an object out, adds one, or sends another history is
//! refused, rather than believed.

use std::collections::{BTreeMap, BTreeSet};

use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_domain::{DeltaError, Generation, GenerationError, Manifest, SignatureError};
use publet_store::{Store, StoreError};
use thiserror::Error;

use crate::{Client, ClientError};

/// What a synchronization did.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Synced {
    /// The generation the replica held before, or none if it held no history
    /// from the genesis.
    pub from: Option<u64>,
    /// The generation it holds now.
    pub to: u64,
    /// How many objects were stored.
    pub stored: usize,
    /// How many members the domain has.
    pub members: usize,
    /// What a reader should know about the records: each one that nobody
    /// signed. A peer can leave the signatures out of a first copy, and this
    /// is then the only sign of it.
    pub warnings: Vec<String>,
}

/// Why a replica was not brought up to date.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SyncError {
    /// The peer could not be asked.
    #[error(transparent)]
    Client(#[from] ClientError),
    /// The replica could not be read or written.
    #[error(transparent)]
    Store(#[from] StoreError),
    /// What the peer sent is not the domain.
    #[error("refused, so nothing was stored: {0}")]
    Refused(#[from] Refusal),
}

/// What was wrong with what a peer sent.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum Refusal {
    /// A record's signature does not hold.
    #[error(transparent)]
    Signature(#[from] SignatureError),
    /// The records do not make one history of the domain.
    #[error(transparent)]
    History(#[from] DeltaError),
    /// A record is malformed.
    #[error(transparent)]
    Record(#[from] GenerationError),
    /// The domain's manifest did not arrive, and is not held.
    #[error("the domain's manifest was not sent, or is not a manifest")]
    NoManifest,
    /// A record is not the one held, or already sent, for its index.
    #[error("another record of generation {index} was sent: the peer shows a different history")]
    OtherHistory {
        /// The index both records claim.
        index: u64,
    },
    /// The history ends elsewhere than at the generation asked for.
    #[error("generation {asked} was asked for, and the history ends at {reached}")]
    OtherEnd {
        /// The generation asked for.
        asked: u64,
        /// The last generation there is a record of.
        reached: u64,
    },
    /// Members of the domain neither arrived nor are held.
    #[error("{} member(s) of the domain were left out, the first {first}", .count)]
    LeftOut {
        /// How many.
        count: usize,
        /// The first of them.
        first: String,
    },
    /// An object arrived that the domain does not account for.
    #[error("{cid} was sent, and is not in the domain")]
    NotInDomain {
        /// The object.
        cid: String,
    },
}

/// Bring `store`'s replica of `domain` up to generation `to`, or to the
/// latest `client`'s peer has.
///
/// A replica that does not hold the genesis asks for the whole domain, which
/// ends at the peer's latest generation. The requests carry the domain and at
/// most two integers, and nothing about which objects are held (Section
/// 14.3.2).
///
/// # Complexity
///
/// Reads and parses every object `store` holds, to find the domain's records
/// and signatures. Then it computes the membership root of each record, from
/// the genesis, whatever was held before.
///
/// # Errors
///
/// Returns [`SyncError`] if the peer cannot be asked, the store cannot be
/// used, or what arrived is not the domain. In the last case nothing was
/// stored.
///
/// # Examples
///
/// ```
/// # use std::sync::Arc;
/// #
/// # use publet_algorithms::membership::Membership;
/// # use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// # use publet_net::{Client, Node, router};
/// # use publet_store::Store;
/// # use publet_net::sync;
/// # /// Stores a domain with one claim, and returns its name and the claim's.
/// # fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
/// #     let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
/// #     let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
/// #     let text = |value: &str| Value::Text(value.to_owned());
/// #
/// #     let claim = object("claim.prose")
/// #         .field("class", text("definitional"))
/// #         .field("lang", text("en"))
/// #         .field("content", text("spring tide: a tide of greatest range"))
/// #         .build()?;
/// #     let member = Cid::of(&claim, HashAlg::DEFAULT);
/// #     let root = Membership::new([member.to_string()]).root();
/// #     let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
/// #     let manifest = object("domain")
/// #         .field("label", text("tides"))
/// #         .field("snapshot", text(&snapshot.to_string()))
/// #         .field("bound", Value::Uint(1_000_000))
/// #         .field("size", Value::Uint(claim.len() as u64))
/// #         .build()?;
/// #     let domain = Cid::of(&manifest, HashAlg::Sha2_256);
/// #     let genesis = object("generation")
/// #         .field("domain", text(&domain.to_string()))
/// #         .field("index", Value::Uint(0))
/// #         .field("snapshot", text(&snapshot.to_string()))
/// #         .field("added", Value::Array(vec![text(&member.to_string())]))
/// #         .build()?;
/// #
/// #     store.put(&member, &claim)?;
/// #     store.put(&domain, &manifest)?;
/// #     store.declare(&domain, &[member.to_string()])?;
/// #     store.put_generation(&domain, 0, &genesis)?;
/// #     Ok((domain, member))
/// # }
/// # /// Serves a store on a free port, and returns its address.
/// # async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
/// #     let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
/// #     let peer = format!("http://{}", listener.local_addr()?);
/// #     let app = router(Node::new(Arc::new(store)));
/// #     tokio::spawn(async move { axum::serve(listener, app).await });
/// #     Ok(peer)
/// # }
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let dir = tempfile::tempdir()?;
/// # let store = Store::open(&dir.path().join("peer.redb"))?;
/// // `publish` and `serve` are in the crate's own example.
/// let (domain, claim) = publish(&store)?;
/// let client = Client::new(&serve(store).await?)?;
///
/// let replica = Store::open(&dir.path().join("replica.redb"))?;
/// let first = sync(&client, &replica, &domain, None).await?;
/// assert_eq!((first.from, first.to, first.members), (None, 0, 1));
/// assert!(replica.contains(&claim)?);
///
/// // Asked again, it continues from the generation it holds.
/// let again = sync(&client, &replica, &domain, None).await?;
/// assert_eq!((again.from, again.stored), (Some(0), 0));
///
/// // A peer that does not have the generation asked for is an error.
/// let ahead = sync(&client, &replica, &domain, Some(5)).await;
/// assert!(ahead.is_err());
/// # Ok(())
/// # }
/// ```
pub async fn sync(
    client: &Client,
    store: &Store,
    domain: &Cid,
    to: Option<u64>,
) -> Result<Synced, SyncError> {
    let mut held = Held::read(store, domain)?;
    // publet-net 0.6 left replicas with every record but the genesis, which no
    // delta sends. They take in the whole domain, as a new replica does.
    let from = if held.records.contains_key(&0) {
        held.records.keys().next_back().copied()
    } else {
        None
    };
    let received = match from {
        None => client.pack(domain).await?,
        Some(from) => {
            let to = match to {
                Some(to) => to,
                None => latest(client, domain).await?,
            };
            if to <= from {
                Vec::new()
            } else {
                client.delta(domain, from, to).await?
            }
        }
    };

    let checked = check(store, &mut held, received, domain)?;
    if let Some(asked) = to
        && asked > checked.to
    {
        return Err(Refusal::OtherEnd {
            asked,
            reached: checked.to,
        }
        .into());
    }
    let mut stored = 0;
    for (cid, bytes) in &checked.objects {
        if !store.contains(cid)? {
            store.put(cid, bytes)?;
            stored += 1;
        }
    }
    Ok(Synced {
        from,
        to: checked.to,
        stored,
        members: checked.members,
        warnings: checked.warnings,
    })
}

/// The peer's latest generation: one past its nearest checkpoint, and the
/// genesis when there is none.
async fn latest(client: &Client, domain: &Cid) -> Result<u64, ClientError> {
    let points = client.checkpoints(domain).await?;
    // The number is the peer's, so it can be the last there is.
    Ok(points
        .iter()
        .max()
        .map_or(0, |nearest| nearest.saturating_add(1)))
}

/// What a replica holds that says which history of a domain it is at.
struct Held {
    /// The domain's records, by index.
    records: BTreeMap<u64, (Cid, Generation)>,
    /// Those records, with every signature and key held.
    signing: Vec<(Cid, Vec<u8>)>,
}

impl Held {
    fn read(store: &Store, domain: &Cid) -> Result<Self, SyncError> {
        let mut held = Self {
            records: BTreeMap::new(),
            signing: Vec::new(),
        };
        for name in store.cids()? {
            let Ok(cid) = name.parse::<Cid>() else {
                continue;
            };
            let Some(bytes) = store.get(&cid)? else {
                continue;
            };
            let Ok(parsed) = Object::parse(&bytes) else {
                continue;
            };
            match parsed.peek().kind() {
                "generation" => {
                    if let Ok(record) = Generation::from_object(parsed.peek())
                        && record.domain == *domain
                    {
                        held.records.insert(record.index, (cid.clone(), record));
                        held.signing.push((cid, bytes));
                    }
                }
                "sig" | "key" => held.signing.push((cid, bytes)),
                _ => {}
            }
        }
        Ok(held)
    }
}

/// What arrived, once it is known to be the domain.
struct Checked {
    to: u64,
    members: usize,
    objects: Vec<(Cid, Vec<u8>)>,
    warnings: Vec<String>,
}

/// Check what arrived, with what is held, against the domain asked for.
fn check(
    store: &Store,
    held: &mut Held,
    received: Vec<Vec<u8>>,
    domain: &Cid,
) -> Result<Checked, SyncError> {
    let mut manifest = store.get(domain)?;
    let mut objects = Vec::new();
    let mut others = Vec::new();
    let mut signatures = Vec::new();
    for bytes in received {
        let kind = Object::parse(&bytes).map(|o| o.peek().kind().to_owned());
        match kind.as_deref() {
            Ok("domain") if domain.verifies(&bytes) => {
                objects.push((domain.clone(), bytes.clone()));
                manifest = Some(bytes);
            }
            Ok("generation") => match record_of(&bytes, domain)? {
                Some(record) => {
                    // The interface names a record by sha2-256, as its
                    // signatures and the record after it do.
                    let cid = Cid::of(&bytes, HashAlg::Sha2_256);
                    let index = record.index;
                    if held
                        .records
                        .get(&index)
                        .is_some_and(|(known, _)| *known != cid)
                    {
                        return Err(Refusal::OtherHistory { index }.into());
                    }
                    held.records.insert(index, (cid.clone(), record));
                    held.signing.push((cid.clone(), bytes.clone()));
                    objects.push((cid, bytes));
                }
                None => others.push(bytes),
            },
            Ok("sig") => signatures.push(bytes),
            _ => others.push(bytes),
        }
    }

    let snapshot = manifest
        .and_then(|bytes| {
            let parsed = Object::parse(&bytes).ok()?;
            Manifest::from_object(parsed.peek()).ok()
        })
        .ok_or(Refusal::NoManifest)?
        .snapshot;
    let history: Vec<(Cid, Generation)> = held.records.values().cloned().collect();
    let membership = publet_domain::replay(&history, &snapshot).map_err(Refusal::from)?;
    let to = history.last().map_or(0, |(_, record)| record.index);

    // An object is named by one of two hashes, and it is what refers to it
    // that says which: a record its member, a signature its key.
    let mut names: BTreeSet<String> = history
        .iter()
        .flat_map(|(_, record)| record.added.iter().map(ToString::to_string))
        .collect();
    let records: BTreeSet<String> = history.iter().map(|(cid, _)| cid.to_string()).collect();
    for bytes in signatures {
        let (target, author) = target_and_author(&bytes);
        let of_record = target.is_some_and(|target| records.contains(&target));
        if of_record {
            names.extend(author);
        }
        let member = named(&bytes, &names);
        if !of_record && member.is_none() {
            return Err(not_in_domain(&bytes));
        }
        let cid = member.unwrap_or_else(|| Cid::of(&bytes, HashAlg::DEFAULT));
        held.signing.push((cid.clone(), bytes.clone()));
        objects.push((cid, bytes));
    }
    for bytes in others {
        let cid = named(&bytes, &names).ok_or_else(|| not_in_domain(&bytes))?;
        if Object::parse(&bytes).is_ok_and(|o| o.peek().kind() == "key") {
            held.signing.push((cid.clone(), bytes.clone()));
        }
        objects.push((cid, bytes));
    }

    let graph = publet_domain::signature_graph(&held.signing);
    let chain: Vec<Cid> = history.into_iter().map(|(cid, _)| cid).collect();
    let warnings = publet_domain::check_records(&graph, &chain).map_err(Refusal::from)?;

    let arrived: BTreeSet<String> = objects.iter().map(|(cid, _)| cid.to_string()).collect();
    let mut missing = Vec::new();
    for member in membership.members() {
        let is_held = match member.parse::<Cid>() {
            Ok(cid) => store.contains(&cid)?,
            Err(_) => false,
        };
        if !is_held && !arrived.contains(member) {
            missing.push(member.clone());
        }
    }
    if let Some(first) = missing.first() {
        return Err(Refusal::LeftOut {
            count: missing.len(),
            first: first.clone(),
        }
        .into());
    }
    Ok(Checked {
        to,
        members: membership.len(),
        objects,
        warnings,
    })
}

/// The record `bytes` holds, if it is one of `domain`'s.
fn record_of(bytes: &[u8], domain: &Cid) -> Result<Option<Generation>, Refusal> {
    let Ok(parsed) = Object::parse(bytes) else {
        return Ok(None);
    };
    let record = Generation::from_object(parsed.peek())?;
    Ok((record.domain == *domain).then_some(record))
}

/// What a `sig` object signs, and whose it is.
fn target_and_author(bytes: &[u8]) -> (Option<String>, Option<String>) {
    let Ok(parsed) = Object::parse(bytes) else {
        return (None, None);
    };
    let object = parsed.peek();
    (
        object
            .body()
            .get("target")
            .and_then(Value::as_text)
            .map(ToOwned::to_owned),
        Some(object.author().to_string()),
    )
}

/// The one of `names` that `bytes` hash to.
fn named(bytes: &[u8], names: &BTreeSet<String>) -> Option<Cid> {
    [HashAlg::DEFAULT, HashAlg::Sha2_256]
        .into_iter()
        .map(|alg| Cid::of(bytes, alg))
        .find(|cid| names.contains(&cid.to_string()))
}

fn not_in_domain(bytes: &[u8]) -> SyncError {
    Refusal::NotInDomain {
        cid: Cid::of(bytes, HashAlg::DEFAULT).to_string(),
    }
    .into()
}
