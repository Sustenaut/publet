/*!
Retrieval for the [Publet Protocol]: an HTTP client and server for signed,
content-addressed objects, and [`sync`], which copies a domain from a peer that
need not be trusted (Section 14.4 of the specification).

Here is a domain served by one node and copied by another:

```
use std::sync::Arc;

use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_net::{Client, Node, router};
use publet_store::Store;

/// Stores a domain with one claim, and returns its name and the claim's.
fn publish(store: &Store) -> Result<(Cid, Cid), Box<dyn std::error::Error>> {
    let alice = Cid::of(b"alice's key", HashAlg::Sha2_256).to_string();
    let object = |kind| Object::builder(kind, &alice).created("2026-10-05T00:00:00Z");
    let text = |value: &str| Value::Text(value.to_owned());

    let claim = object("claim.prose")
        .field("class", text("definitional"))
        .field("lang", text("en"))
        .field("content", text("spring tide: a tide of greatest range"))
        .build()?;
    let member = Cid::of(&claim, HashAlg::DEFAULT);
    let root = Membership::new([member.to_string()]).root();
    let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;
    let manifest = object("domain")
        .field("label", text("tides"))
        .field("snapshot", text(&snapshot.to_string()))
        .field("bound", Value::Uint(1_000_000))
        .field("size", Value::Uint(claim.len() as u64))
        .build()?;
    let domain = Cid::of(&manifest, HashAlg::Sha2_256);
    let genesis = object("generation")
        .field("domain", text(&domain.to_string()))
        .field("index", Value::Uint(0))
        .field("snapshot", text(&snapshot.to_string()))
        .field("added", Value::Array(vec![text(&member.to_string())]))
        .build()?;

    store.put(&member, &claim)?;
    store.put(&domain, &manifest)?;
    store.declare(&domain, &[member.to_string()])?;
    store.put_generation(&domain, 0, &genesis)?;
    Ok((domain, member))
}

/// Serves a store on a free port, and returns its address.
async fn serve(store: Store) -> Result<String, Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let peer = format!("http://{}", listener.local_addr()?);
    let app = router(Node::new(Arc::new(store)));
    tokio::spawn(async move { axum::serve(listener, app).await });
    Ok(peer)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let store = Store::open(&dir.path().join("peer.redb"))?;
    let (domain, claim) = publish(&store)?;
    let client = Client::new(&serve(store).await?)?;

    let replica = Store::open(&dir.path().join("replica.redb"))?;
    let synced = publet_net::sync(&client, &replica, &domain, None).await?;
    assert_eq!(synced.members, 1);
    assert!(replica.contains(&claim)?);
    // Nobody signed the genesis. The manifest covers it, so that is a warning.
    assert_eq!(synced.warnings.len(), 1);
    Ok(())
}
```

[Publet Protocol]: https://github.com/Sustenaut/publet/blob/main/design/spec/specification.md

# Overview

* [`sync`] brings a replica of a domain up to date. It stores nothing unless
  what arrived, with what is held, is the whole domain and nothing else. It
  takes in the records that the domain's manifest covers, and after those only
  what the author of the manifest vouches for, by a signature on the record or
  on a later one. An unsigned record that it takes in is a warning in
  [`Synced::warnings`].
* [`Client`] asks one peer for objects, for a domain or for part of its
  history. [`Client::object`] checks the bytes against the identifier asked
  for, and [`Client::proof`] that an object is in a domain, or is not.
  [`Client::pack`] and [`Client::delta`] return what the peer sent, which
  [`sync`] checks.
  [`Limits`] are how long it waits and how much it takes.
* [`Node`] and [`router`] serve a `publet_store::Store`. A replica is served
  once it is [`declare`]d.
* [`wire`] is the format of a stream of objects.

The rest of this page is:

* [Examples](#examples): a peer that leaves something out.
* [Why this crate?](#why-this-crate): what a synchronizing reader discloses.
* [Related crates](#related-crates): what was considered instead, and why not.
* [Crate features](#crate-features), [Minimum Rust version](#minimum-rust-version)
  and [Versioning](#versioning).

Longer documents live in [`_documentation`]: how every item is
[tested](crate::_documentation::testing), how each dependency is
[vouched for](crate::_documentation::supply_chain), and the project's
[security](crate::_documentation::security) policy.

# Examples

## Example: a peer that leaves something out

This peer has the domain's manifest and nothing else. The replica stores
nothing, not even the manifest:

```
use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_net::{Client, SyncError, sync, wire};
use publet_store::Store;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256).to_string();
    let manifest = Object::builder("domain", &name("alice's key"))
        .created("2026-10-05T00:00:00Z")
        .field("label", Value::Text("tides".into()))
        .field("snapshot", Value::Text(name("the membership root")))
        .field("bound", Value::Uint(1_000_000))
        .field("size", Value::Uint(1000))
        .build()?;
    let domain = Cid::of(&manifest, HashAlg::Sha2_256);

    let pack = wire::pack(&[manifest]);
    let app = axum::Router::new().fallback(move || async move { pack });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let client = Client::new(&format!("http://{}", listener.local_addr()?))?;
    tokio::spawn(async move { axum::serve(listener, app).await });

    let dir = tempfile::tempdir()?;
    let replica = Store::open(&dir.path().join("replica.redb"))?;
    let refused = sync(&client, &replica, &domain, None).await;
    assert!(matches!(refused, Err(SyncError::Refused(_))));
    assert!(replica.is_empty()?);
    Ok(())
}
```

# Why this crate?

What a reader holds says what they have been working on. A protocol that asks
the reader for a list of what it has, in order to send only the rest, collects
that list at every peer.

Here no route accepts such a list. A reader that catches up names a domain and
two generations, and gets what the domain gained between them. A reader that
wants a domain for the first time gets the whole of it. The peer learns which
domain is followed, and how far behind the reader was.

The peer is not trusted either. Each record's membership root is computed
from the members it leaves, and must be the root the record declares. A peer
that leaves a member out, adds one, or shows another history is refused, and
nothing it sent is stored.

# Related crates

Crates that do similar jobs, and why this one takes another approach. The
documentation and the source of each were read at the version shown.

| Crate | Version | What it is | Why not here |
|---|---|---|---|
| [`iroh-blobs`](https://crates.io/crates/iroh-blobs) | 0.105.0 | Content-addressed blobs over QUIC | It names a blob by its BLAKE3 hash, and Section 4.2 names an object by SHA-2. It checks the bytes of a collection, and what the collection means is up to the application, such as which members a domain gained or lost. |
| [`gix-protocol`](https://crates.io/crates/gix-protocol) | 0.69.0 | The client side of git's protocols | A fetch negotiates: the client sends the commits it has, so the server can compute what is missing. That is the list this protocol does not disclose. |

What this crate builds on: [`axum`](https://crates.io/crates/axum) for the
server, [`reqwest`](https://crates.io/crates/reqwest) for the client,
[`publet-store`](https://crates.io/crates/publet-store) for the replica, and
[`publet-domain`](https://crates.io/crates/publet-domain) for the history.

# Crate features

None. Everything in the crate is always available. TLS is `rustls`, with the
root certificates of `webpki-roots` and not the system's.

# Minimum Rust version

This crate requires Rust 1.98 (its `rust-version`), the version publet is
developed and tested with. The minimum may rise in a release that bumps the
minor version, and never in a patch release.

# Versioning

Versions follow Cargo's convention: below 1.0, a breaking change bumps the
minor version (`0.6.x` to `0.7.0`) and anything compatible bumps the patch.
From the first release under its own version, 0.6.2, each change to the public
API is checked against the last release (its `publet-net-v` tag) by
[`cargo-semver-checks`](https://crates.io/crates/cargo-semver-checks), so a
release cannot break the API without its changelog saying so.
*/
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
#![deny(missing_docs)]

mod client;
mod proof;
mod server;
mod sync;
pub mod wire;

pub use client::{Client, ClientError, Limits};
pub use server::{Node, router};
pub use sync::{Refusal, SyncError, Synced, declare, sync};

/// Longer documents: testing, the supply chain and security.
///
/// These modules hold no code. Each is a document, kept in the repository as
/// Markdown and rendered here so it is versioned with the crate.
// Prose documents, one of them generated: clippy's backtick rule for API
// docs does not fit them.
#[allow(clippy::doc_markdown)]
pub mod _documentation {
    /// How every public item is tested: the examples in its documentation, and
    /// the tests that say they cover it.
    #[doc = include_str!("../TESTING.md")]
    pub mod testing {}

    /// Every crate this one depends on, and how its code is vouched for.
    #[doc = include_str!("../SUPPLY-CHAIN.md")]
    pub mod supply_chain {}

    /// How to report a vulnerability, and what is checked before each release.
    #[doc = include_str!("../SECURITY.md")]
    pub mod security {}
}

/// The README's examples, run as tests without being rendered twice.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
