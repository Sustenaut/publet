//! The retrieval interface (Section 14.4).
//!
//! Every route is a read of content-addressed data or an offer of one
//! object. **There is deliberately no endpoint that accepts a list of
//! identifiers a client holds.** `have`/`want` negotiation would let a peer
//! compute a minimal transfer, and would also hand it a fingerprint of what
//! the reader has been working with, forfeiting most of what local-first
//! operation provides (Section 14.3.2). Synchronization discloses one
//! integer instead: the generation the reader is at.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg, Object};
use publet_store::Store;

/// A generation record, and the membership after it.
type Proved = (Cid, Arc<Membership>);

/// A node that serves what a store holds, for [`router`].
#[derive(Clone)]
pub struct Node {
    store: Arc<Store>,
    /// The membership of each domain that a proof was asked of, with the
    /// record it is the membership after. A proof is a short answer that
    /// anyone may ask for, and this keeps it from costing the whole history.
    proved: Arc<Mutex<BTreeMap<String, Proved>>>,
}

impl Node {
    /// Serve from `store`.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::sync::Arc;
    ///
    /// use publet_net::Node;
    /// use publet_store::Store;
    ///
    /// # let dir = tempfile::tempdir()?;
    /// let store = Arc::new(Store::open(&dir.path().join("store.redb"))?);
    /// // The store stays usable here, and what is put in it is served at once.
    /// let node = Node::new(Arc::clone(&store));
    /// # let _ = node;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn new(store: Arc<Store>) -> Self {
        Self {
            store,
            proved: Arc::default(),
        }
    }

    /// The members of `domain` at its latest generation.
    fn membership(&self, domain: &Cid) -> Result<Arc<Membership>, StatusCode> {
        let failed = |_| StatusCode::INTERNAL_SERVER_ERROR;
        let store = &self.store;
        served(store, domain)?;
        let head = match store.head_generation(domain).map_err(failed)? {
            Some(head) => store.generation(domain, head).map_err(failed)?,
            None => None,
        }
        .map(|record| Cid::of(&record, HashAlg::Sha2_256));
        // A poisoned lock is a request that stopped half-way, and each entry
        // is written whole.
        let proved = || self.proved.lock().unwrap_or_else(PoisonError::into_inner);
        let name = domain.to_string();
        if let Some((record, membership)) = proved().get(&name)
            && Some(record) == head.as_ref()
        {
            return Ok(Arc::clone(membership));
        }
        let (members, _) = history_of(store, domain)?;
        let membership = Arc::new(Membership::new(members));
        if let Some(record) = head {
            proved().insert(name, (record, Arc::clone(&membership)));
        }
        Ok(membership)
    }
}

/// The retrieval interface over `node`, as an [`axum::Router`].
///
/// | Request | Answer |
/// |---|---|
/// | `GET /pub/v1/set` | The domains served, one identifier a line |
/// | `GET /pub/v1/object/{cid}` | One object |
/// | `POST /pub/v1/object` | `202` if the object offered was taken, `409` if it was held, `400` if it is no object |
/// | `GET /pub/v1/domain/{cid}` | The domain's manifest |
/// | `GET /pub/v1/domain/{cid}/pack` | The whole domain, as a [pack](crate::wire) |
/// | `GET /pub/v1/domain/{cid}/generation/{index}` | One generation record |
/// | `GET /pub/v1/domain/{cid}/delta/{from}/{to}` | What came after `from`, up to `to`, as a pack |
/// | `GET /pub/v1/domain/{cid}/checkpoints` | The generations a reader may continue from, one a line |
/// | `GET /pub/v1/domain/{cid}/proof/{member}` | A proof that `member` is in the domain at its latest generation, or that it is not, as JSON |
///
/// A domain that is not declared is `404` in every route about a domain but the
/// one for its manifest, which like `object` answers for whatever is held, by
/// its name (Section 13.2). What is not held is `404` too, and a malformed identifier is `400`.
///
/// [`Client::proof`](crate::Client::proof) asks for a proof and checks it. The
/// JSON has `member`, `finding` (`present` or `absent`), and the `size` and
/// `root` of the membership tree, which is RFC 6962's over the members'
/// identifiers in sorted order. With `present` come the member's `index` and
/// the `path` of hashes from it to the root. With `absent` come the members on
/// either side of where it would be, `before` and `after`, each an `index`,
/// `member` and `path`, or `null`.
///
/// This table is the conformance surface. A route that accepts a list of
/// identifiers from the client would violate Section 14.3.2, and the test
/// suite asserts over this list.
///
/// # Examples
///
/// ```
/// # use std::sync::Arc;
/// # use publet_net::{Client, Node, router};
/// # use publet_store::Store;
/// # #[tokio::main]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let dir = tempfile::tempdir()?;
/// # let store = Store::open(&dir.path().join("store.redb"))?;
/// let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
/// let peer = format!("http://{}", listener.local_addr()?);
/// let app = router(Node::new(Arc::new(store)));
/// tokio::spawn(async move { axum::serve(listener, app).await });
///
/// // An empty store serves no domain.
/// assert!(Client::new(&peer)?.declared_set().await?.is_empty());
/// # Ok(())
/// # }
/// ```
pub fn router(node: Node) -> Router {
    Router::new()
        .route("/pub/v1/set", get(declared_set))
        .route("/pub/v1/object/{cid}", get(object))
        .route("/pub/v1/object", post(offer))
        .route("/pub/v1/domain/{cid}", get(manifest))
        .route("/pub/v1/domain/{cid}/pack", get(pack_domain))
        .route("/pub/v1/domain/{cid}/generation/{index}", get(generation))
        .route("/pub/v1/domain/{cid}/delta/{from}/{to}", get(delta))
        .route("/pub/v1/domain/{cid}/checkpoints", get(checkpoints))
        .route("/pub/v1/domain/{cid}/proof/{member}", get(proof))
        .with_state(node)
}

/// The domains this node has declared it serves (Section 13.2).
async fn declared_set(State(node): State<Node>) -> Result<String, StatusCode> {
    let declared = node
        .store
        .declared()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(declared.join("\n") + "\n")
}

/// Query mode: one object by identifier.
///
/// R12 and Section 13.2 make service within a declared set unconditional, so a
/// held object is always returned. Not-found means not held, never a
/// judgement about the object.
async fn object(State(node): State<Node>, Path(cid): Path<String>) -> Result<Vec<u8>, StatusCode> {
    let parsed: Cid = cid.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    match node.store.get(&parsed) {
        Ok(Some(bytes)) => Ok(bytes),
        Ok(None) => Err(StatusCode::NOT_FOUND),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// Offer one object. Never a list: see the module note.
async fn offer(State(node): State<Node>, body: Bytes) -> StatusCode {
    let cid = Cid::of(&body, HashAlg::Sha2_256);
    match node.store.contains(&cid) {
        Ok(true) => StatusCode::CONFLICT,
        Ok(false) => match node.store.put(&cid, &body) {
            Ok(()) => StatusCode::ACCEPTED,
            Err(_) => StatusCode::BAD_REQUEST,
        },
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

async fn manifest(
    State(node): State<Node>,
    Path(cid): Path<String>,
) -> Result<Vec<u8>, StatusCode> {
    object(State(node), Path(cid)).await
}

/// A whole domain as one stream: its manifest, its generation records with
/// their signatures and the keys that made them, and every object it holds.
///
/// It is what a reader with no history of the domain takes in (Section
/// 14.3.1), so it carries what that reader needs to check it (Section 14.1.1).
async fn pack_domain(
    State(node): State<Node>,
    Path(cid): Path<String>,
) -> Result<Vec<u8>, StatusCode> {
    let domain: Cid = cid.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    let store = &node.store;
    let (members, history) = history_of(store, &domain)?;

    let mut objects = Vec::new();
    if let Ok(Some(manifest)) = store.get(&domain) {
        objects.push(manifest);
    }
    let records: Vec<String> = history
        .iter()
        .map(|record| Cid::of(record, HashAlg::Sha2_256).to_string())
        .collect();
    objects.extend(history);
    let mut signatures = signatures_of(store, &records)?;
    objects.append(&mut signatures);
    objects.extend(
        members
            .iter()
            .filter_map(|member| member.parse::<Cid>().ok())
            .filter_map(|member| store.get(&member).ok().flatten()),
    );
    Ok(crate::wire::pack(&objects))
}

/// A domain's members at its latest generation, and its generation records.
///
/// What the later generations added is not in the declared set, which is the
/// manifest's, so the records' changes are made to it.
fn history_of(store: &Store, domain: &Cid) -> Result<(BTreeSet<String>, Vec<Vec<u8>>), StatusCode> {
    let mut members: BTreeSet<String> = store
        .members_of(domain)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?
        .into_iter()
        .collect();
    let head = store
        .head_generation(domain)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let mut records = Vec::new();
    for index in head.into_iter().flat_map(|head| 0..=head) {
        let Some(record) = store
            .generation(domain, index)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        else {
            continue;
        };
        if let Ok(Ok(stated)) =
            Object::parse(&record).map(|o| publet_domain::Generation::from_object(o.peek()))
        {
            members.extend(stated.added.iter().map(ToString::to_string));
            for removal in &stated.removed {
                members.remove(&removal.cid.to_string());
            }
        }
        records.push(record);
    }
    Ok((members, records))
}

/// Refuse a domain that is not declared, as one that is not held: a replica
/// has the records too, and who follows a domain is not for a stranger to ask.
fn served(store: &Store, domain: &Cid) -> Result<(), StatusCode> {
    store
        .members_of(domain)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .map(|_| ())
        .ok_or(StatusCode::NOT_FOUND)
}

/// One generation record, by index.
async fn generation(
    State(node): State<Node>,
    Path((cid, index)): Path<(String, u64)>,
) -> Result<Vec<u8>, StatusCode> {
    let domain: Cid = cid.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    served(&node.store, &domain)?;
    node.store
        .generation(&domain, index)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)
}

/// Generation records and the objects they add, from one index to another.
///
/// The request carries two integers. It carries no list of what the client
/// holds, and there is no variant that accepts one.
async fn delta(
    State(node): State<Node>,
    Path((cid, from, to)): Path<(String, u64, u64)>,
) -> Result<Vec<u8>, StatusCode> {
    let domain: Cid = cid.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    if to < from {
        return Err(StatusCode::BAD_REQUEST);
    }
    served(&node.store, &domain)?;
    // Nothing comes after a generation up to itself. Below, `from` is less
    // than `to`, so the one after it is a number too.
    if to == from {
        return Ok(crate::wire::pack(&[]));
    }
    let mut objects = Vec::new();
    let mut records = Vec::new();
    for index in (from + 1)..=to {
        let record = node
            .store
            .generation(&domain, index)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::NOT_FOUND)?;
        records.push(Cid::of(&record, HashAlg::Sha2_256).to_string());
        objects.push(record);
    }
    // Each record's signatures, and the keys that made them, travel with it,
    // so the client can check the records before it trusts them (Section
    // 14.1.1).
    objects.extend(signatures_of(&node.store, &records)?);
    // The objects each record adds travel with it, so applying the delta
    // needs no further round trips.
    let added = node
        .store
        .added_between(&domain, from, to)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    for member in added {
        let Ok(parsed) = member.parse::<Cid>() else {
            continue;
        };
        if let Ok(Some(bytes)) = node.store.get(&parsed) {
            objects.push(bytes);
        }
    }
    Ok(crate::wire::pack(&objects))
}

/// The `sig` objects held whose target is one of `records`, and the key
/// objects of their authors: read from the store's signature index, so a
/// delta costs what it sends, not a walk of everything held.
///
/// A key that took over from another comes with that one, and with both
/// signatures of the rotation (Section 10.5), so a client can follow the keys
/// back to the one the domain's manifest names.
fn signatures_of(store: &Store, records: &[String]) -> Result<Vec<Vec<u8>>, StatusCode> {
    let mut out = Vec::new();
    let mut keys = Vec::new();
    for record in records {
        for (sig, author) in store
            .signatures_of(record)
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        {
            let Ok(cid) = sig.parse::<Cid>() else {
                continue;
            };
            if let Ok(Some(bytes)) = store.get(&cid) {
                keys.push(author);
                out.push(bytes);
            }
        }
    }
    let mut sent = BTreeSet::new();
    while let Some(key) = keys.pop() {
        if !sent.insert(key.clone()) {
            continue;
        }
        let Ok(cid) = key.parse::<Cid>() else {
            continue;
        };
        let Ok(Some(bytes)) = store.get(&cid) else {
            continue;
        };
        if let Some(previous) = crate::sync::rotated_from(&bytes) {
            for (sig, author) in store
                .signatures_of(&key)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            {
                if (author == key || author == previous)
                    && let Ok(cid) = sig.parse::<Cid>()
                    && let Ok(Some(bytes)) = store.get(&cid)
                {
                    out.push(bytes);
                }
            }
            keys.push(previous);
        } else {
            // A key without `rotates` continues the key a link names, if the
            // link stands: both keys signed it (Section 10.5). Such a link
            // comes with both its rotation signatures, and the earlier key
            // is followed too. One begun and never finished is not sent.
            let get = |cid: &Cid| store.get(cid).ok().flatten();
            let mut standing: Vec<(Vec<Vec<u8>>, Vec<u8>, String)> = Vec::new();
            for (entry, author) in store
                .signatures_of(&key)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            {
                let Ok(link_cid) = entry.parse::<Cid>() else {
                    continue;
                };
                let Some(link_bytes) = get(&link_cid) else {
                    continue;
                };
                let Some(link) = crate::sync::link_of(&link_bytes) else {
                    continue;
                };
                if author != key || link.to != key {
                    continue;
                }
                let Ok(from) = link.from.parse::<Cid>() else {
                    continue;
                };
                let Some(from_bytes) = get(&from) else {
                    continue;
                };
                let sigs: Vec<Vec<u8>> = store
                    .signatures_of(&link_cid.to_string())
                    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                    .into_iter()
                    .filter(|(_, signer)| *signer == key || *signer == link.from)
                    .filter_map(|(sig, _)| get(&sig.parse::<Cid>().ok()?))
                    .collect();
                let over: Vec<&[u8]> = sigs.iter().map(Vec::as_slice).collect();
                if crate::sync::link_stands(
                    (&link_cid, &link_bytes),
                    (&cid, &bytes),
                    (&from, &from_bytes),
                    &over,
                ) {
                    standing.push((sigs, link_bytes, link.from));
                }
            }
            // Standing links that name different earlier keys link nothing.
            let froms: BTreeSet<&String> = standing.iter().map(|(_, _, from)| from).collect();
            if froms.len() == 1 {
                for (sigs, link_bytes, from) in standing {
                    out.extend(sigs);
                    out.push(link_bytes);
                    keys.push(from);
                }
            }
        }
        out.push(bytes);
    }
    Ok(out)
}

/// Checkpoint origins a client may sync from.
async fn checkpoints(
    State(node): State<Node>,
    Path(cid): Path<String>,
) -> Result<String, StatusCode> {
    let domain: Cid = cid.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    served(&node.store, &domain)?;
    let head = node
        .store
        .head_generation(&domain)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    let points = publet_domain::checkpoints(head);
    Ok(points
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n")
}

/// A proof that one member is in a domain at its latest generation, or that it
/// is not, for the client to check.
async fn proof(
    State(node): State<Node>,
    Path((cid, member)): Path<(String, String)>,
) -> Result<String, StatusCode> {
    let domain: Cid = cid.parse().map_err(|_| StatusCode::BAD_REQUEST)?;
    let member = member
        .parse::<Cid>()
        .map_err(|_| StatusCode::BAD_REQUEST)?
        .to_string();
    let membership = node.membership(&domain)?;
    crate::proof::write(&member, &membership.prove(&member), &membership.root())
        .ok_or(StatusCode::INTERNAL_SERVER_ERROR)
}
