//! A peer that changes what it sends: for each thing it could leave out, and
//! for something it could add, the replica stores nothing. And what a replica
//! that took a domain in can do with it.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value, sign, verifying_key};
use publet_domain::PURPOSE;
use publet_net::{Client, Node, Refusal, SyncError, Synced, declare, router, sync, wire};
use publet_store::{Store, StoreError};

fn text(value: &(impl ToString + ?Sized)) -> Value {
    Value::Text(value.to_string())
}

const SEED: [u8; 32] = [7; 32];

/// Alice's key, whose author is the public key in it.
fn key() -> Vec<u8> {
    let public = verifying_key(SigAlg::DEFAULT, &SEED).unwrap();
    let fields = vec![
        ("alg", text(SigAlg::DEFAULT.id())),
        ("pubkey", Value::Bytes(public.clone())),
        ("principal", text("human")),
    ];
    object_by(&Cid::of(&public, HashAlg::DEFAULT), "key", fields)
}

fn object(kind: &str, fields: Vec<(&str, Value)>) -> Vec<u8> {
    object_by(&Cid::of(&key(), HashAlg::DEFAULT), kind, fields)
}

fn object_by(author: &Cid, kind: &str, fields: Vec<(&str, Value)>) -> Vec<u8> {
    let mut builder = Object::builder(kind, &author.to_string()).created("2026-10-05T00:00:00Z");
    for (field, value) in fields {
        builder = builder.field(field, value);
    }
    builder.build().unwrap()
}

fn claim(n: usize) -> Vec<u8> {
    object(
        "claim.prose",
        vec![
            ("class", text("definitional")),
            ("lang", text("en")),
            ("content", text(&format!("claim {n}"))),
        ],
    )
}

fn root(members: &[Cid]) -> Cid {
    let root = Membership::new(members.iter().map(ToString::to_string)).root();
    Cid::from_digest(HashAlg::Sha2_256, &root).unwrap()
}

/// A domain of three claims and two later generations of one claim each, the
/// last of them signed: its name, and everything a peer sends of it.
fn domain() -> (Cid, Vec<Vec<u8>>) {
    let claims: Vec<Vec<u8>> = (0..5).map(claim).collect();
    let members: Vec<Cid> = claims
        .iter()
        .map(|bytes| Cid::of(bytes, HashAlg::DEFAULT))
        .collect();
    let manifest = object(
        "domain",
        vec![
            ("label", text("tides")),
            ("snapshot", text(&root(members.get(..3).unwrap()))),
            ("bound", Value::Uint(1_000_000)),
            ("size", Value::Uint(1000)),
        ],
    );
    let name = Cid::of(&manifest, HashAlg::Sha2_256);
    let mut sent = vec![manifest];
    let mut parent: Option<Cid> = None;
    for (index, (from, to)) in (0u64..).zip([(0, 3), (3, 4), (4, 5)]) {
        let added = members.get(from..to).unwrap().iter().map(text).collect();
        let mut fields = vec![
            ("domain", text(&name)),
            ("index", Value::Uint(index)),
            ("snapshot", text(&root(members.get(..to).unwrap()))),
            ("added", Value::Array(added)),
        ];
        fields.extend(parent.map(|parent| ("parent", text(&parent))));
        let record = object("generation", fields);
        parent = Some(Cid::of(&record, HashAlg::Sha2_256));
        sent.push(record);
    }
    let last = sent.last().unwrap();
    let signature = object(
        "sig",
        vec![
            ("target", text(&parent.unwrap())),
            ("alg", text(SigAlg::DEFAULT.id())),
            (
                "value",
                Value::Bytes(sign(SigAlg::DEFAULT, &SEED, PURPOSE, last).unwrap()),
            ),
            ("purpose", text(PURPOSE)),
        ],
    );
    sent.extend(claims);
    sent.extend([key(), signature]);
    (name, sent)
}

/// A client of a peer that answers as `app` does.
async fn serve(app: axum::Router) -> Client {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let peer = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    Client::new(&peer).unwrap()
}

/// Copy `domain` into an empty replica, from a peer that sends `objects`
/// whatever it is asked.
async fn take_in(domain: &Cid, objects: &[Vec<u8>]) -> (Result<Synced, SyncError>, Store) {
    let pack = wire::pack(objects);
    let client = serve(axum::Router::new().fallback(move || async move { pack })).await;

    let dir = tempfile::tempdir().unwrap();
    let replica = Store::open(&dir.path().join("replica.redb")).unwrap();
    (sync(&client, &replica, domain, None).await, replica)
}

// covers: sync, Synced
#[tokio::test]
async fn a_whole_domain_is_stored() {
    let (domain, sent) = domain();
    let (synced, replica) = take_in(&domain, &sent).await;
    let synced = synced.unwrap();
    assert_eq!((synced.from, synced.to, synced.members), (None, 2, 5));
    assert_eq!(synced.stored, sent.len());
    assert_eq!(replica.cids().unwrap().len(), sent.len());
}

// covers: sync, SyncError, Refusal
#[tokio::test]
async fn whatever_is_left_out_is_noticed() {
    let (domain, sent) = domain();
    let last_record = 3;
    for left_out in 0..sent.len() {
        let mut objects = sent.clone();
        objects.remove(left_out);
        let (result, replica) = take_in(&domain, &objects).await;
        assert!(
            matches!(result, Err(SyncError::Refused(_))),
            "left out object {left_out}: {result:?}"
        );
        assert!(replica.is_empty().unwrap(), "stored without {left_out}");
        if left_out == last_record {
            // The claim it added is then one that nothing accounts for.
            assert!(matches!(
                result,
                Err(SyncError::Refused(Refusal::NotInDomain { .. }))
            ));
        }
    }
}

// covers: sync, SyncError, Refusal
#[tokio::test]
async fn whatever_is_added_is_noticed() {
    let (domain, sent) = domain();
    for extra in [claim(99), b"not an object".to_vec()] {
        let (result, replica) = take_in(&domain, &[sent.clone(), vec![extra]].concat()).await;
        assert!(
            matches!(result, Err(SyncError::Refused(Refusal::NotInDomain { .. }))),
            "{result:?}"
        );
        assert!(replica.is_empty().unwrap());
    }
}

// covers: sync, Synced
#[tokio::test]
async fn a_checkpoint_at_the_last_index_there_is_is_only_a_number() {
    // A replica that holds the domain asks the peer how far it is. The peer
    // names the last index there is as its checkpoint, and then has nothing.
    let (domain, sent) = domain();
    let (_, replica) = take_in(&domain, &sent).await;
    let app = axum::Router::new()
        .route(
            "/pub/v1/domain/{cid}/checkpoints",
            axum::routing::get(|| async { u64::MAX.to_string() }),
        )
        .fallback(|| async { wire::pack(&[]) });
    let synced = sync(&serve(app).await, &replica, &domain, None)
        .await
        .unwrap();
    assert_eq!((synced.from, synced.to, synced.stored), (Some(2), 2, 0));
}

// covers: declare, sync
#[tokio::test]
async fn a_replica_serves_what_it_took_in() {
    let (domain, sent) = domain();
    let (_, replica) = take_in(&domain, &sent).await;
    let held = replica.cids().unwrap();
    let replica = Arc::new(replica);
    let client = serve(router(Node::new(Arc::clone(&replica)))).await;
    // What a reader follows is not published until the reader says so.
    assert!(client.declared_set().await.unwrap().is_empty());
    declare(&replica, &domain).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let second = Store::open(&dir.path().join("second.redb")).unwrap();
    let synced = sync(&client, &second, &domain, None).await.unwrap();
    assert_eq!((synced.from, synced.to, synced.members), (None, 2, 5));
    assert_eq!(second.cids().unwrap(), held);
}

// covers: declare
#[tokio::test]
async fn a_domain_without_its_records_is_not_declared() {
    let (domain, sent) = domain();
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("store.redb")).unwrap();
    store.put(&domain, sent.first().unwrap()).unwrap();
    assert!(matches!(
        declare(&store, &domain),
        Err(StoreError::MembershipMismatch { .. })
    ));
    assert!(store.declared().unwrap().is_empty());
}

/// A replica that holds all of `sent` as objects, and has its last `listed`
/// records in the generation table: what publet-net 0.6 stored, and a sync that
/// was stopped while it listed those.
fn unlisted(dir: &std::path::Path, domain: &Cid, sent: &[Vec<u8>], listed: usize) -> Store {
    let replica = Store::open(&dir.join("replica.redb")).unwrap();
    for bytes in sent {
        let alg = match Object::parse(bytes).unwrap().peek().kind() {
            "domain" | "generation" => HashAlg::Sha2_256,
            _ => HashAlg::DEFAULT,
        };
        replica.put(&Cid::of(bytes, alg), bytes).unwrap();
    }
    for (index, record) in (0u64..).zip(sent.get(1..4).unwrap()).skip(3 - listed) {
        replica.put_generation(domain, index, record).unwrap();
    }
    replica
}

/// A client of a peer that is at generation `latest`, and sends `objects` as
/// what came after any other.
async fn ahead(latest: u64, objects: &[Vec<u8>]) -> Client {
    let (checkpoint, delta) = ((latest - 1).to_string(), wire::pack(objects));
    let app = axum::Router::new()
        .route(
            "/pub/v1/domain/{cid}/checkpoints",
            axum::routing::get(|| async { checkpoint }),
        )
        .fallback(move || async move { delta });
    serve(app).await
}

// covers: sync, Synced
#[tokio::test]
async fn a_replica_with_its_records_as_objects_only_continues_from_them() {
    let (domain, sent) = domain();
    for listed in 0..3 {
        let dir = tempfile::tempdir().unwrap();
        let replica = unlisted(dir.path(), &domain, &sent, listed);
        let client = ahead(2, &[]).await;
        let synced = sync(&client, &replica, &domain, None).await.unwrap();
        assert_eq!((synced.from, synced.to, synced.stored), (Some(2), 2, 0));
        for (index, record) in (0u64..).zip(sent.get(1..4).unwrap()) {
            let listed = replica.generation(&domain, index).unwrap();
            assert_eq!(listed.as_ref(), Some(record));
        }
    }
}

// covers: sync, SyncError, Refusal
#[tokio::test]
async fn a_replica_with_its_records_as_objects_only_keeps_to_its_history() {
    let (domain, sent) = domain();
    let other = object(
        "generation",
        vec![
            ("domain", text(&domain)),
            ("index", Value::Uint(1)),
            ("snapshot", text(&domain)),
            ("added", Value::Array(vec![])),
        ],
    );
    for listed in 0..3 {
        let dir = tempfile::tempdir().unwrap();
        let replica = unlisted(dir.path(), &domain, &sent, listed);
        let client = ahead(3, std::slice::from_ref(&other)).await;
        let refused = sync(&client, &replica, &domain, None).await;
        assert!(
            matches!(
                refused,
                Err(SyncError::Refused(Refusal::OtherHistory { index: 1 }))
            ),
            "{refused:?}"
        );
    }
}
