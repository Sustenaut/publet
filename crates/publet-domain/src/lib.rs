/*!
Domains of the [Publet Protocol]: a bounded collection of objects that a
reader holds in full, and the signed history of its membership (Section 14 of
the specification).

Here is a history replayed from its first record, which is how a reader checks
a domain that someone else sent:

```
use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg};
use publet_domain::{Generation, replay};

let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
let root = Membership::new([name("a member").to_string()]).root();
let snapshot = Cid::from_digest(HashAlg::Sha2_256, &root).ok_or("no digest")?;

let genesis = Generation {
    domain: name("the domain's manifest"),
    index: 0,
    parent: None,
    snapshot: snapshot.clone(),
    added: vec![name("a member")],
    removed: vec![],
};
// `snapshot` is the root that the domain's manifest names.
let members = replay(&[(name("the record"), genesis)], &snapshot)?;
assert_eq!(members.members(), [name("a member").to_string()]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

[Publet Protocol]: https://github.com/Sustenaut/publet/blob/main/design/spec/specification.md

# Overview

A domain has a bound on its size, and holds everything its members depend on.
The bound makes a full replica affordable. A full replica lets a reader read
without telling anyone what, and find everything that refers to an object.

* [`Manifest`] is the object that names a domain: its bound, its size, and the
  membership root it began with. [`check_depends_closure`] and
  [`check_equivalence_closure`] check that a membership leaves nothing out.
* [`Generation`] is one record of the history: the members added, the members
  removed and why, and the membership root after both.
  [`Generation::check_against`] refuses a removal that is not declared.
* [`replay`] follows a history from its first record, and [`apply`] continues
  one from a membership already held. Both compute each root they accept, so
  the peer that sent the records need not be trusted.
* [`check_publisher`] checks that the author of the domain's manifest vouches
  for each record that the manifest does not cover.
* [`check_records`] checks that one publisher signed the records, in
  a graph that [`signature_graph`] makes from the objects held.
* [`Witness`] is what an observer saw of a domain, and [`detect_split_views`]
  finds a publisher that showed different histories to different observers.

The crate reads objects and compares them. It opens no file and no connection:
`publet-store` keeps a replica, and `publet-net` fetches one.

The rest of this page is:

* [Examples](#examples): a reader that catches up.
* [Why this crate?](#why-this-crate): what the records add to a Merkle root.
* [Related crates](#related-crates): what was considered instead, and why not.
* [Crate features](#crate-features), [Minimum Rust version](#minimum-rust-version)
  and [Versioning](#versioning).

Longer documents live in [`_documentation`]: how every item is
[tested](crate::_documentation::testing), how each dependency is
[vouched for](crate::_documentation::supply_chain), and the project's
[security](crate::_documentation::security) policy.

# Examples

## Example: a removal is declared, with its reason

```
use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg};
use publet_domain::{Generation, Removal, RemovalCause, apply};

let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
let held = Membership::new([name("one").to_string(), name("two").to_string()]);
let left = Membership::new([name("one").to_string()]);

let record = Generation {
    domain: name("the domain's manifest"),
    index: 8,
    parent: Some(name("record 7")),
    snapshot: Cid::from_digest(HashAlg::Sha2_256, &left.root()).ok_or("no digest")?,
    added: vec![],
    removed: vec![Removal {
        cid: name("two"),
        cause: RemovalCause::Tombstone,
        reference: name("the tombstone of two"),
    }],
};
record.check_against(&held, &left)?;
assert_eq!(apply(&held, 7, &[record])?, left);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Example: how many records a reader far behind skips

```
use publet_domain::fetches_required;

assert_eq!(fetches_required(0, 300), 4);
```

# Why this crate?

A Merkle root says whether a membership is the one its publisher declared. It
does not say what changed, or why. A reader would find a removal only by
comparing two memberships, and only a reader that looked. A [`Generation`]
states every change and accounts for every removal. One that hides a removal
is malformed, so every reader that checks it finds out.

The root alone also does not say which domain it belongs to. [`replay`] takes
the root that the manifest names, and the manifest's identifier is the
domain's, so a valid history of another domain is refused.

# Related crates

Crates that do similar jobs, and why this one takes another approach. The
documentation and the source of each were read at the version shown.

| Crate | Version | What it is | Why not here |
|---|---|---|---|
| [`tough`](https://crates.io/crates/tough) | 0.24.1 | A client for repositories of The Update Framework | Its snapshot role lists the version of each metadata file. It has no record of what changed since the last one, or of why something was removed. |
| [`ct-merkle`](https://crates.io/crates/ct-merkle) | 0.3.0 | The Merkle tree of Certificate Transparency (RFC 6962) | It proves that a log only grew. A domain's membership also shrinks, by removals that must be accounted for. |

What this crate builds on: [`publet-core`](https://crates.io/crates/publet-core)
for objects, identifiers and signatures,
[`publet-graph`](https://crates.io/crates/publet-graph) for relations and keys,
and [`publet-algorithms`](https://crates.io/crates/publet-algorithms) for the
membership root and the checkpoint schedule.

# Crate features

None. Everything in the crate is always available.

# Minimum Rust version

This crate requires Rust 1.88 (its `rust-version`). CI builds it there. The
minimum may rise in a release that bumps the minor version, and never in a
patch release.

# Versioning

Versions follow Cargo's convention: below 1.0, a breaking change bumps the
minor version (`0.6.x` to `0.7.0`) and anything compatible bumps the patch.
From the first release under its own version, 0.6.2, each change to the public
API is checked against the last release (its `publet-domain-v` tag) by
[`cargo-semver-checks`](https://crates.io/crates/cargo-semver-checks), so a
release cannot break the API without its changelog saying so.
*/
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]
#![deny(missing_docs)]

mod delta;
mod generation;
mod manifest;
mod signature;
mod witness;

pub use delta::{DeltaError, apply, checkpoints, fetches_required, hex, replay};
pub use generation::{Generation, GenerationError, Removal, RemovalCause};
pub use manifest::{Manifest, ManifestError, check_depends_closure, check_equivalence_closure};
pub use signature::{
    PURPOSE, RecordSignature, SignatureError, check_publisher, check_records, record_signature,
    records_of, signature_graph, unsigned_accepted,
};
pub use witness::{SplitView, Witness, detect_split_views};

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
