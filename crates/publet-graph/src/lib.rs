//! The object graph: typed views, edge indices, lineage, dependency
//! closures, equivalence classes, and definitional divergence.
//!
//! This crate implements Sections 5 through 9 of the specification. It
//! answers structural questions over a set of verified objects and makes no
//! judgements: whose assertions count is a viewpoint question, which belongs
//! to `publet-eval`. Where a computation needs that input -- equivalence
//! classes, divergence -- the predicate is a parameter rather than an
//! assumption.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

mod assumption;
pub mod attest;
mod data;
mod divergence;
mod document;
mod edition;
mod error;
mod graph;
mod lint;
pub mod personhood;
mod quantity;
mod singular;
mod view;

pub use assumption::{Assumption, Basis, Triage};
pub use data::{ABOUT, Cell, Column, Data, Source, View, sources};
pub use divergence::{Divergence, TermConflict, TermPartition, compare, partition};
pub use document::{Anchor, Bind, Document, Item, Role};
pub use error::GraphError;
pub use graph::{
    AUTHORED, Dropped, Graph, KEY_LINK, LEGACY_CUTOFF, Lineage, LineageView, MAX_ROTATIONS,
    ROTATION_PURPOSE, SignatureStatus, after_legacy_cutoff, key_of, signature_verifies,
};
pub use lint::{Finding, check, check_in};
pub use quantity::{
    Binding, Boundary, Computes, ConceptForm, ConceptRelation, Definition, Describes,
    EDITION_SECTIONS, Edition, Family, Member, Parameter, ParameterType, RelationForm, Slot,
    Solves, Tally,
};
pub use singular::{Fact, PathError, segment};
pub use view::{Annotation, Class, Key, Principal, ProseClaim, Relation, RelationKind};

pub mod load;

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
