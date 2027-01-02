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
//! * each record after the membership that the domain's manifest names is
//!   signed, or a later one is, by the author of the manifest or a key that
//!   continues it;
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

use publet_algorithms::membership::Membership;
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
    /// signed. The domain's manifest covers it, or a later signature does.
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
    /// A record's signature does not hold, or a record needs one and has none.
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
/// Reads the domain's records, and the signatures and keys over them, and no
/// other object held. Then it computes the membership root of each record,
/// from the genesis, whatever was held before. A store with no genesis of the
/// domain in its generation table is read whole, once: publet-net 0.7 and
/// earlier put the records there as objects only. Where the table has a
/// genesis, a record that is held as an object only, after those the table
/// lists, is not read.
///
/// For the key links that arrived (Section 10.5), it hashes each object that
/// arrived once more, and indexes them and the signatures by name, so the
/// step grows with what the peer sent. Each link is then checked against
/// its two keys and its own signatures.
///
/// # Errors
///
/// Returns [`SyncError`] if the peer cannot be asked or sends more than the
/// client's [`Limits`](crate::Limits) allow, the store cannot be used, or what
/// arrived is not the domain. Unless the store failed, nothing was stored.
///
/// # Serving what was taken in
///
/// A replica serves the domain once it is declared, and never by itself: a
/// node publishes its declared set (Section 13.2), so that is the reader's
/// choice. See [`declare`]. A node over a store with an undeclared replica does
/// still answer for an object in it, the domain's manifest too, to anyone who
/// asks for that object by its name.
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
    // The records go last, so a replica that is stopped part-way holds all
    // that the records it holds account for, and continues there.
    let mut stored = 0;
    for (cid, bytes) in &checked.objects {
        if !store.contains(cid)? {
            store.put(cid, bytes)?;
            stored += 1;
        }
    }
    for (index, cid, bytes) in &checked.records {
        if !store.contains(cid)? {
            store.put(cid, bytes)?;
            stored += 1;
        }
        if held.listed > 0 {
            store.put_generation(domain, *index, bytes)?;
        }
    }
    // A table with a genesis is believed to have every record held, so the
    // genesis is the last to go in. Until then the store is read whole again.
    if held.listed == 0 {
        for (index, _, bytes) in checked.records.iter().rev() {
            store.put_generation(domain, *index, bytes)?;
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

/// Declare `domain`, which [`sync`] took in, so that a [`crate::Node`] over
/// `store` serves it.
///
/// A declared domain is served to anyone, and named to anyone who asks what
/// the node serves (Section 13.2). One that is not declared is not, and its
/// objects can still be asked for one by one, by name.
///
/// # Errors
///
/// Returns [`StoreError`] if the store cannot be used, or does not hold the
/// domain's manifest and the records up to the membership it names.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg};
/// use publet_net::declare;
/// use publet_store::{Store, StoreError};
///
/// # let dir = tempfile::tempdir()?;
/// let store = Store::open(&dir.path().join("replica.redb"))?;
/// // Nothing was synchronized, so there is nothing to serve.
/// let domain = Cid::of(b"a domain", HashAlg::Sha2_256);
/// let refused = declare(&store, &domain);
/// assert!(matches!(refused, Err(StoreError::ManifestNotHeld { .. })));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn declare(store: &Store, domain: &Cid) -> Result<(), StoreError> {
    let snapshot = store
        .get(domain)?
        .and_then(|bytes| manifest_of(&bytes))
        .map(|(_, snapshot)| snapshot);
    let mut members = BTreeSet::new();
    for (_, record, _) in listed(store, domain)? {
        members.extend(record.added.iter().map(ToString::to_string));
        for removal in &record.removed {
            members.remove(&removal.cid.to_string());
        }
        if Some(&record.snapshot) == snapshot.as_ref() {
            break;
        }
    }
    // The store compares their root with the manifest's.
    store.declare(domain, &members.into_iter().collect::<Vec<_>>())
}

/// The records of `domain` in the store's generation table, from the genesis
/// to the last before a gap.
fn listed(store: &Store, domain: &Cid) -> Result<Vec<(Cid, Generation, Vec<u8>)>, StoreError> {
    let mut records = Vec::new();
    for index in 0.. {
        let Some(bytes) = store.generation(domain, index)? else {
            break;
        };
        match record_of(&bytes, domain) {
            Ok(Some(record)) if record.index == index => {
                // The interface names a record by sha2-256, as its
                // signatures and the record after it do.
                records.push((Cid::of(&bytes, HashAlg::Sha2_256), record, bytes));
            }
            _ => break,
        }
    }
    Ok(records)
}

/// The author of the domain manifest in `bytes`, and the membership root it
/// names.
fn manifest_of(bytes: &[u8]) -> Option<(Cid, Cid)> {
    let parsed = Object::parse(bytes).ok()?;
    let stated = Manifest::from_object(parsed.peek()).ok()?;
    Some((parsed.peek().author().clone(), stated.snapshot))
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
    /// Those records, with the signatures over them, the keys that made
    /// those, and what each key continues.
    signing: Vec<(Cid, Vec<u8>)>,
    /// How many of the records are in the store's generation table.
    listed: usize,
    /// What was looked up in the store already, by name.
    followed: BTreeSet<String>,
}

impl Held {
    fn read(store: &Store, domain: &Cid) -> Result<Self, StoreError> {
        let mut held = Self {
            records: BTreeMap::new(),
            signing: Vec::new(),
            listed: 0,
            followed: BTreeSet::new(),
        };
        let mut records = listed(store, domain)?;
        held.listed = records.len();
        if records.is_empty() {
            records = scan(store, domain)?;
        }
        let names = records.iter().map(|(cid, _, _)| cid.to_string()).collect();
        for (cid, record, bytes) in records {
            held.signing.push((cid.clone(), bytes));
            held.records.insert(record.index, (cid, record));
        }
        held.follow(store, names)?;
        Ok(held)
    }

    /// Add what `store` holds about each of `names`, a record or a key: the
    /// signatures over it, and the keys and key links they lead to.
    fn follow(&mut self, store: &Store, mut names: Vec<String>) -> Result<(), StoreError> {
        while let Some(name) = names.pop() {
            if !self.followed.insert(name.clone()) {
                continue;
            }
            for (sig, author) in store.signatures_of(&name)? {
                names.extend([sig, author]);
            }
            let Ok(cid) = name.parse::<Cid>() else {
                continue;
            };
            if let Some(bytes) = store.get(&cid)?
                && let Some(more) = signing_names(&bytes)
            {
                names.extend(more);
                self.signing.push((cid, bytes));
            }
        }
        Ok(())
    }
}

/// The records of `domain` among all the objects `store` holds.
fn scan(store: &Store, domain: &Cid) -> Result<Vec<(Cid, Generation, Vec<u8>)>, StoreError> {
    let mut records = Vec::new();
    for name in store.cids()? {
        let Ok(cid) = name.parse::<Cid>() else {
            continue;
        };
        let Some(bytes) = store.get(&cid)? else {
            continue;
        };
        if Object::parse(&bytes).is_ok_and(|o| o.peek().kind() == "generation")
            && let Ok(Some(record)) = record_of(&bytes, domain)
        {
            records.push((cid, record, bytes));
        }
    }
    Ok(records)
}

/// The keys that a signature, a key or a key link names, or none if `bytes`
/// are none of those.
fn signing_names(bytes: &[u8]) -> Option<Vec<String>> {
    let parsed = Object::parse(bytes).ok()?;
    let object = parsed.peek();
    let fields: &[&str] = match object.kind() {
        "sig" => &[],
        "key" => &["rotates"],
        publet_graph::KEY_LINK => &["from", "to"],
        _ => return None,
    };
    let mut names = vec![object.author().to_string()];
    names.extend(
        fields
            .iter()
            .filter_map(|field| object.body().get(*field)?.as_text().map(ToOwned::to_owned)),
    );
    Some(names)
}

/// What arrived, once it is known to be the domain.
struct Checked {
    to: u64,
    members: usize,
    /// What arrived beside the records.
    objects: Vec<(Cid, Vec<u8>)>,
    /// The records that are not in the store's generation table, in order.
    records: Vec<(u64, Cid, Vec<u8>)>,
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
                    held.signing.push((cid, bytes));
                }
                None => others.push(bytes),
            },
            Ok("sig") => signatures.push(bytes),
            _ => others.push(bytes),
        }
    }

    let (publisher, snapshot) = manifest
        .and_then(|bytes| manifest_of(&bytes))
        .ok_or(Refusal::NoManifest)?;
    let history: Vec<(Cid, Generation)> = held.records.values().cloned().collect();
    let membership = publet_domain::replay(&history, &snapshot).map_err(Refusal::from)?;
    let to = history.last().map_or(0, |(_, record)| record.index);

    account_for(&history, signatures, others, held, &mut objects)?;
    // What is held about the records and keys that arrived counts too, such
    // as a link that names another earlier key.
    let arrived = objects
        .iter()
        .filter_map(|(cid, bytes)| Some((cid, signing_names(bytes)?)))
        .flat_map(|(cid, names)| names.into_iter().chain([cid.to_string()]))
        .chain(history.iter().map(|(cid, _)| cid.to_string()))
        .collect();
    held.follow(store, arrived)?;

    let graph = publet_domain::signature_graph(&held.signing);
    let chain: Vec<Cid> = history.iter().map(|(cid, _)| cid.clone()).collect();
    let warnings = publet_domain::check_records(&graph, &chain).map_err(Refusal::from)?;
    publet_domain::check_publisher(&graph, &publisher, &snapshot, &history)
        .map_err(Refusal::from)?;

    all_members_there(store, &membership, &objects)?;
    let bytes: BTreeMap<String, &Vec<u8>> = held
        .signing
        .iter()
        .map(|(cid, bytes)| (cid.to_string(), bytes))
        .collect();
    let records = history
        .iter()
        .skip(held.listed)
        .filter_map(|(cid, record)| {
            Some((
                record.index,
                cid.clone(),
                (*bytes.get(&cid.to_string())?).clone(),
            ))
        })
        .collect();
    Ok(Checked {
        to,
        members: membership.len(),
        objects,
        records,
        warnings,
    })
}

/// Name each object that arrived beside the records, and refuse one that the
/// domain's records do not account for: a member, a signature over a record,
/// the key that made it, and the keys which that one took over from.
fn account_for(
    history: &[(Cid, Generation)],
    signatures: Vec<Vec<u8>>,
    others: Vec<Vec<u8>>,
    held: &mut Held,
    objects: &mut Vec<(Cid, Vec<u8>)>,
) -> Result<(), SyncError> {
    // An object is named by one of two hashes, and it is what refers to it
    // that says which: a record its member, a signature its key.
    let mut names: BTreeSet<String> = history
        .iter()
        .flat_map(|(_, record)| record.added.iter().map(ToString::to_string))
        .collect();
    let records: BTreeSet<String> = history.iter().map(|(cid, _)| cid.to_string()).collect();
    let signers: BTreeSet<String> = signatures
        .iter()
        .filter_map(|bytes| match target_and_author(bytes) {
            (Some(target), author) if records.contains(&target) => author,
            _ => None,
        })
        .collect();
    let links = links_of(&others, &signatures);
    let rotations = rotations_behind(&signers, &others, &links);
    names.extend(signers);
    names.extend(rotations.values().cloned());
    // A link that a key in the chain took over by is named by the hash the
    // rotation signatures over it use, and those signatures are its two keys'.
    let linked: BTreeMap<String, (String, String)> = links
        .iter()
        .filter(|(_, link)| rotations.get(&link.to) == Some(&link.from))
        .map(|(cid, link)| (cid.clone(), (link.to.clone(), link.from.clone())))
        .collect();
    // Of a link's two names, the one its signatures use, as the graph checks
    // them against the link by that name.
    let targets: BTreeSet<String> = signatures
        .iter()
        .filter_map(|bytes| target_and_author(bytes).0)
        .collect();
    names.extend(linked.keys().filter(|cid| targets.contains(*cid)).cloned());
    for bytes in signatures {
        let accounted = match target_and_author(&bytes) {
            (Some(target), Some(author)) => {
                records.contains(&target)
                    || rotations
                        .get(&target)
                        .is_some_and(|previous| author == target || author == *previous)
                    || linked
                        .get(&target)
                        .is_some_and(|(to, from)| author == *to || author == *from)
            }
            _ => false,
        };
        let member = named(&bytes, &names);
        if !accounted && member.is_none() {
            return Err(not_in_domain(&bytes));
        }
        let cid = member.unwrap_or_else(|| Cid::of(&bytes, HashAlg::DEFAULT));
        held.signing.push((cid.clone(), bytes.clone()));
        objects.push((cid, bytes));
    }
    for bytes in others {
        let cid = named(&bytes, &names).ok_or_else(|| not_in_domain(&bytes))?;
        if Object::parse(&bytes)
            .is_ok_and(|o| o.peek().kind() == "key" || o.peek().kind() == publet_graph::KEY_LINK)
        {
            held.signing.push((cid.clone(), bytes.clone()));
        }
        objects.push((cid, bytes));
    }
    Ok(())
}

/// Refuse a domain with a member that neither arrived nor is held.
fn all_members_there(
    store: &Store,
    membership: &Membership,
    objects: &[(Cid, Vec<u8>)],
) -> Result<(), SyncError> {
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
    Ok(())
}

/// A key link (Section 10.5): the key it links, `to`, and the earlier key
/// it links that one to, `from`.
#[derive(Clone)]
pub(crate) struct Link {
    pub(crate) to: String,
    pub(crate) from: String,
}

/// Each key link among `objects` that stands (Section 10.5): both its keys
/// signed it for rotation, among `signatures`, by the rule the signature
/// graph applies. Each is held under both identifiers its rotation
/// signatures may name it by, with what it links. A link begun and never
/// finished, or signed by one key alone, is not one, so it neither links
/// nor stands against a link that does.
fn links_of(objects: &[Vec<u8>], signatures: &[Vec<u8>]) -> BTreeMap<String, Link> {
    // What arrived, looked up by name once, so a peer that sends many links
    // costs what it sends and no more.
    let by_name: BTreeMap<String, &[u8]> = objects
        .iter()
        .flat_map(|bytes| {
            [HashAlg::DEFAULT, HashAlg::Sha2_256]
                .map(|alg| (Cid::of(bytes, alg).to_string(), bytes.as_slice()))
        })
        .collect();
    let mut over: BTreeMap<String, Vec<&[u8]>> = BTreeMap::new();
    for sig in signatures {
        if let Some(target) = target_and_author(sig).0 {
            over.entry(target).or_default().push(sig);
        }
    }
    let key = |name: &str| Some((name.parse::<Cid>().ok()?, *by_name.get(name)?));
    objects
        .iter()
        .filter_map(|bytes| Some((bytes, link_of(bytes)?)))
        .flat_map(|(bytes, link)| {
            [HashAlg::DEFAULT, HashAlg::Sha2_256]
                .map(|alg| (Cid::of(bytes, alg), bytes, link.clone()))
        })
        .filter(|(cid, bytes, link)| {
            let (Some((to, to_bytes)), Some((from, from_bytes))) = (key(&link.to), key(&link.from))
            else {
                return false;
            };
            let sigs = over.get(&cid.to_string()).map_or(&[][..], Vec::as_slice);
            link_stands((cid, bytes), (&to, to_bytes), (&from, from_bytes), sigs)
        })
        .map(|(cid, _, link)| (cid.to_string(), link))
        .collect()
}

/// Whether the key link `link` links its key `to` to the earlier key
/// `from` by [`publet_graph::Graph::rotated_from`]'s own rule, among the
/// two key objects and `signatures` alone (Section 10.5).
pub(crate) fn link_stands(
    link: (&Cid, &[u8]),
    to: (&Cid, &[u8]),
    from: (&Cid, &[u8]),
    signatures: &[&[u8]],
) -> bool {
    let mut graph = publet_graph::Graph::new();
    let named = signatures
        .iter()
        .map(|bytes| (Cid::of(bytes, HashAlg::DEFAULT), *bytes));
    for (cid, bytes) in [
        (link.0.clone(), link.1),
        (to.0.clone(), to.1),
        (from.0.clone(), from.1),
    ]
    .into_iter()
    .chain(named)
    {
        if let Ok(verified) = Object::parse(bytes).and_then(|o| o.verify(&cid)) {
            let _ = graph.insert(&cid, verified);
        }
    }
    graph.rotated_from(to.0).as_ref() == Some(from.0)
}

/// What the `key-link` object in `bytes` links, if it is one its `to` key
/// authored.
pub(crate) fn link_of(bytes: &[u8]) -> Option<Link> {
    let parsed = Object::parse(bytes).ok()?;
    let object = parsed.peek();
    if object.kind() != publet_graph::KEY_LINK {
        return None;
    }
    let text = |field: &str| {
        object
            .body()
            .get(field)
            .and_then(Value::as_text)
            .map(ToOwned::to_owned)
    };
    let (to, from) = (text("to")?, text("from")?);
    (object.author().to_string() == to && to != from).then_some(Link { to, from })
}

/// The keys that `signers` took over from, directly or not: each key that
/// rotates another, with the one it rotates, among the key objects in
/// `objects`, and each key without `rotates` that exactly one earlier key
/// is linked to by `links`. Whether both signed the rotation or the link
/// is not checked here: the signature graph checks that.
fn rotations_behind(
    signers: &BTreeSet<String>,
    objects: &[Vec<u8>],
    links: &BTreeMap<String, Link>,
) -> BTreeMap<String, String> {
    let mut rotated: BTreeMap<String, String> = objects
        .iter()
        .filter_map(|bytes| Some((bytes, rotated_from(bytes)?)))
        .flat_map(|(bytes, previous)| {
            [HashAlg::DEFAULT, HashAlg::Sha2_256]
                .map(|alg| (Cid::of(bytes, alg).to_string(), previous.clone()))
        })
        .collect();
    let mut linked: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for link in links.values() {
        linked
            .entry(link.to.clone())
            .or_default()
            .insert(link.from.clone());
    }
    for (to, froms) in linked {
        if froms.len() == 1 && !rotated.contains_key(&to) {
            rotated.extend(froms.into_iter().map(|from| (to.clone(), from)));
        }
    }
    let mut behind = BTreeMap::new();
    for signer in signers {
        let mut key = signer;
        while let Some(previous) = rotated.get(key) {
            if behind.insert(key.clone(), previous.clone()).is_some() {
                break;
            }
            key = previous;
        }
    }
    behind
}

/// The key that the `key` object in `bytes` says it rotates.
pub(crate) fn rotated_from(bytes: &[u8]) -> Option<String> {
    let parsed = Object::parse(bytes).ok()?;
    let object = parsed.peek();
    (object.kind() == "key")
        .then(|| {
            object
                .body()
                .get("rotates")?
                .as_text()
                .map(ToOwned::to_owned)
        })
        .flatten()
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
