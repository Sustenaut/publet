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
    AUTHORED, Dropped, Graph, LEGACY_CUTOFF, Lineage, LineageView, MAX_ROTATIONS, ROTATION_PURPOSE,
    SignatureStatus, after_legacy_cutoff, key_of, signature_verifies,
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
