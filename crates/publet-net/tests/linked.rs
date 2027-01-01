//! A domain whose publisher's key was linked to a key made without `rotates`
//! (Section 10.5): a node sends a link that both keys signed with the key,
//! and a link only begun neither goes nor counts.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::sync::Arc;

use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value};
use publet_net::{Client, Node, router, sync};
use publet_store::Store;

const CREATED: &str = "2026-11-03T00:00:00Z";

fn build(kind: &str, author: &str, created: &str, fields: &[(&str, Value)]) -> (Cid, Vec<u8>) {
    let mut builder = Object::builder(kind, author).created(created);
    for (name, value) in fields {
        builder = builder.field(name, value.clone());
    }
    let bytes = builder.build().unwrap();
    (Cid::of(&bytes, HashAlg::Sha2_256), bytes)
}

/// A legacy Ed25519 key made from `seed`, with no `rotates`.
struct Key {
    cid: Cid,
    bytes: Vec<u8>,
    secret: [u8; 32],
}

impl Key {
    fn new(seed: u8) -> Self {
        let secret = [seed; 32];
        let public = publet_core::verifying_key(SigAlg::Ed25519, &secret).unwrap();
        let (cid, bytes) = build(
            "key",
            &Cid::of(&public, HashAlg::Sha2_256).to_string(),
            CREATED,
            &[
                ("alg", Value::Text("ed25519".into())),
                ("pubkey", Value::Bytes(public)),
                ("principal", Value::Text("human".into())),
            ],
        );
        Self { cid, bytes, secret }
    }

    fn sign(&self, purpose: &str, target: &Cid, target_bytes: &[u8]) -> (Cid, Vec<u8>) {
        let value = publet_core::sign_legacy_ed25519(&self.secret, purpose, target_bytes).unwrap();
        build(
            "sig",
            &self.cid.to_string(),
            CREATED,
            &[
                ("target", Value::Text(target.to_string())),
                ("alg", Value::Text("ed25519".into())),
                ("value", Value::Bytes(value)),
                ("purpose", Value::Text(purpose.into())),
            ],
        )
    }
}

/// A link of `to` to `from`, made at `created`, signed by `signers`.
fn link(store: &Store, from: &Key, to: &Key, created: &str, signers: &[&Key]) -> Cid {
    let (cid, bytes) = build(
        publet_graph::KEY_LINK,
        &to.cid.to_string(),
        created,
        &[
            ("from", Value::Text(from.cid.to_string())),
            ("to", Value::Text(to.cid.to_string())),
        ],
    );
    store.put(&cid, &bytes).unwrap();
    for signer in signers {
        let (sig, sig_bytes) = signer.sign("rotation", &cid, &bytes);
        store.put(&sig, &sig_bytes).unwrap();
    }
    cid
}

fn snapshot(members: &[String]) -> Cid {
    let root = Membership::new(members.iter().cloned()).root();
    Cid::from_digest(HashAlg::Sha2_256, &root).unwrap()
}

/// A domain of three claims, one generation record for each: the first
/// `publisher`'s and the rest `later`'s, each signed by its author.
fn domain(store: &Store, publisher: &Key, later: &Key) -> Cid {
    let mut members = Vec::new();
    for n in 0..3 {
        let (cid, bytes) = build(
            "claim.prose",
            &publisher.cid.to_string(),
            "2026-09-12T10:00:00Z",
            &[
                ("class", Value::Text("empirical".into())),
                ("lang", Value::Text("en".into())),
                ("content", Value::Text(format!("claim {n}"))),
            ],
        );
        store.put(&cid, &bytes).unwrap();
        members.push(cid.to_string());
    }
    let (domain, manifest) = build(
        "domain",
        &publisher.cid.to_string(),
        "2026-09-12T10:00:00Z",
        &[
            ("label", Value::Text("physics".into())),
            ("snapshot", Value::Text(snapshot(&members[..1]).to_string())),
            ("bound", Value::Uint(1_000_000)),
            ("size", Value::Uint(500)),
        ],
    );
    store.put(&domain, &manifest).unwrap();
    store.declare(&domain, &members[..1]).unwrap();
    let mut parent: Option<Cid> = None;
    for (index, member) in members.iter().enumerate() {
        let author = if index == 0 { publisher } else { later };
        let mut fields = vec![
            ("domain", Value::Text(domain.to_string())),
            ("index", Value::Uint(index as u64)),
        ];
        if let Some(parent) = &parent {
            fields.push(("parent", Value::Text(parent.to_string())));
        }
        fields.extend([
            (
                "snapshot",
                Value::Text(snapshot(&members[..=index]).to_string()),
            ),
            ("added", Value::Array(vec![Value::Text(member.clone())])),
            ("removed", Value::Array(vec![])),
        ]);
        let (record, record_bytes) = build(
            "generation",
            &author.cid.to_string(),
            "2026-09-12T10:00:00Z",
            &fields,
        );
        store
            .put_generation(&domain, index as u64, &record_bytes)
            .unwrap();
        let (sig, sig_bytes) = author.sign("authored", &record, &record_bytes);
        store.put(&sig, &sig_bytes).unwrap();
        parent = Some(record);
    }
    for key in [publisher, later] {
        store.put(&key.cid, &key.bytes).unwrap();
    }
    domain
}

async fn serve(store: Store) -> Client {
    let app = router(Node::new(Arc::new(store)));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    Client::new(&format!("http://{addr}")).unwrap()
}

/// Section 10.5: a link the KMS never signed, begun before the one that was
/// finished -- from the same key, and from another -- does not stand against
/// it, and the node does not send it.
// covers: router, sync
#[tokio::test]
async fn a_link_begun_twice_syncs_by_the_one_both_keys_signed() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("source.redb")).unwrap();
    let (old, kms, other) = (Key::new(1), Key::new(2), Key::new(3));
    let domain = domain(&store, &old, &kms);
    store.put(&other.cid, &other.bytes).unwrap();
    let begun = link(&store, &old, &kms, "2026-11-01T00:00:00Z", &[&old]);
    let elsewhere = link(&store, &other, &kms, "2026-11-02T00:00:00Z", &[&other]);
    let finished = link(&store, &old, &kms, CREATED, &[&old, &kms]);

    let client = serve(store).await;
    let replica = Store::open(&dir.path().join("replica.redb")).unwrap();
    let synced = sync(&client, &replica, &domain, None).await.unwrap();
    assert_eq!(synced.to, 2);
    assert!(replica.contains(&finished).unwrap());
    assert!(!replica.contains(&begun).unwrap());
    assert!(!replica.contains(&elsewhere).unwrap());
}

/// Section 10.5: links that one key alone signed link nothing, so the
/// later records are signed by a key that does not continue the publisher's.
// covers: router, sync
#[tokio::test]
async fn links_only_begun_link_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("source.redb")).unwrap();
    let (old, kms) = (Key::new(1), Key::new(2));
    let domain = domain(&store, &old, &kms);
    link(&store, &old, &kms, "2026-11-01T00:00:00Z", &[&old]);
    link(&store, &old, &kms, CREATED, &[&kms]);

    let client = serve(store).await;
    let replica = Store::open(&dir.path().join("replica.redb")).unwrap();
    let refused = sync(&client, &replica, &domain, None).await;
    assert!(refused.is_err(), "{refused:?}");
}

/// Section 10.5: two links both keys signed, to different earlier keys,
/// link nothing.
// covers: router, sync
#[tokio::test]
async fn finished_links_to_different_earlier_keys_link_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("source.redb")).unwrap();
    let (old, kms, other) = (Key::new(1), Key::new(2), Key::new(3));
    let domain = domain(&store, &old, &kms);
    store.put(&other.cid, &other.bytes).unwrap();
    link(&store, &old, &kms, CREATED, &[&old, &kms]);
    link(&store, &other, &kms, CREATED, &[&other, &kms]);

    let client = serve(store).await;
    let replica = Store::open(&dir.path().join("replica.redb")).unwrap();
    let refused = sync(&client, &replica, &domain, None).await;
    assert!(refused.is_err(), "{refused:?}");
}
