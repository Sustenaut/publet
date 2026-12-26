//! Delta synchronization (Section 14.3.1).
//!
//! A reader at generation *m* advancing to *n* fetches the generation
//! records between them and the objects their `added` lists name. Full
//! retrieval is needed only on first acquisition.
//!
//! Deltas are self-verifying: after applying them the client recomputes the
//! membership root and compares it to the target generation's snapshot. A
//! delta that adds, omits, or substitutes anything fails that comparison, so
//! a client need not trust the peer that served it.

use std::collections::BTreeSet;

use publet_algorithms::membership::Membership;
use publet_core::Cid;
use thiserror::Error;

use crate::Generation;

/// Why a delta could not be applied.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum DeltaError {
    /// The sequence of generation records was not contiguous.
    #[error("delta is not contiguous: expected index {expected}, found {found}")]
    NotContiguous {
        /// The index required next.
        expected: u64,
        /// The index supplied.
        found: u64,
    },
    /// The result did not match the target generation's root.
    #[error(
        "applied delta yields membership root {computed}, not the {expected} \
         the generation declares; the delta added, omitted, or substituted \
         something"
    )]
    RootMismatch {
        /// What the client computed.
        computed: String,
        /// What the generation declared.
        expected: String,
    },
    /// The delta was empty when advancement was requested.
    #[error("no generation records supplied")]
    Empty,
    /// A history began with a record that is not a genesis.
    #[error("the history begins at generation {found}, not at the genesis, generation 0")]
    NoGenesis {
        /// The index it began at.
        found: u64,
    },
    /// A record did not name the record before it as its parent.
    #[error("generation {index} does not follow the record before it: its `parent` is another")]
    NotFollowing {
        /// The index of the record.
        index: u64,
    },
    /// No record reached the membership the domain's manifest commits to.
    #[error("no generation reaches {expected}, the membership root the domain's manifest names")]
    NotTheDomain {
        /// The root the manifest names.
        expected: String,
    },
}

/// Apply a contiguous run of generation records to a membership.
///
/// `start_index` is the generation that `start` is the membership of. Only the
/// root after the last record is compared. The `domain` and `parent` of the
/// records are not read: [`replay`] checks `parent`, and [`records_of`]
/// chooses a domain's records.
///
/// [`records_of`]: crate::records_of
///
/// # Examples
///
/// ```
/// use publet_algorithms::membership::Membership;
/// use publet_core::{Cid, HashAlg};
/// use publet_domain::{DeltaError, Generation, apply};
///
/// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
/// let start = Membership::new([name("one").to_string()]);
/// let both = Membership::new([name("one").to_string(), name("two").to_string()]);
///
/// // Generation 1 adds `two`, and declares the root of the two together.
/// let mut record = Generation {
///     domain: name("the domain"),
///     index: 1,
///     parent: Some(name("the genesis")),
///     snapshot: Cid::from_digest(HashAlg::Sha2_256, &both.root()).ok_or("no digest")?,
///     added: vec![name("two")],
///     removed: vec![],
/// };
/// assert_eq!(apply(&start, 0, &[record.clone()])?, both);
///
/// // A peer that leaves the addition out is found by the root.
/// record.added.clear();
/// assert!(matches!(apply(&start, 0, &[record]), Err(DeltaError::RootMismatch { .. })));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Complexity
///
/// O(m log m) for m members and changes together, and one root over the
/// members that result.
///
/// # Errors
///
/// Returns [`DeltaError::Empty`] if there are no records,
/// [`DeltaError::NotContiguous`] if their indices do not continue
/// `start_index` one by one, and [`DeltaError::RootMismatch`] if the resulting
/// root is not the one the last record declares.
pub fn apply(
    start: &Membership,
    start_index: u64,
    records: &[Generation],
) -> Result<Membership, DeltaError> {
    let mut index = start_index;
    for record in records {
        contiguous(index, record.index)?;
        index = record.index;
    }
    change(start, records)
}

/// Whether `found` is the index after `index`. Both can come from a peer, and
/// nothing comes after the last index there is.
fn contiguous(index: u64, found: u64) -> Result<(), DeltaError> {
    if index.checked_add(1) == Some(found) {
        return Ok(());
    }
    Err(DeltaError::NotContiguous {
        expected: index.saturating_add(1),
        found,
    })
}

/// The membership after `records`, checked against the root the last of them
/// declares.
fn change(start: &Membership, records: &[Generation]) -> Result<Membership, DeltaError> {
    let Some(last) = records.last() else {
        return Err(DeltaError::Empty);
    };
    let mut members: BTreeSet<String> = start.members().iter().cloned().collect();
    for record in records {
        for cid in &record.added {
            members.insert(cid.to_string());
        }
        for removal in &record.removed {
            members.remove(&removal.cid.to_string());
        }
    }

    let result = Membership::new(members);
    // The self-verification. Cheap, and it makes trusting the peer that
    // served the delta unnecessary rather than merely unwise.
    let computed = Cid::from_digest(publet_core::HashAlg::Sha2_256, &result.root());
    if computed.as_ref() != Some(&last.snapshot) {
        return Err(DeltaError::RootMismatch {
            computed: computed.map_or_else(|| "<malformed>".to_owned(), |c| c.to_string()),
            expected: last.snapshot.to_string(),
        });
    }
    Ok(result)
}

/// Replay a domain's history from its genesis, and return the membership
/// after its last record.
///
/// Every record must follow the one before it by `index` and `parent`, and
/// every membership root is recomputed. One of the roots must be `snapshot`,
/// the root the domain's manifest names: a domain is named by its manifest,
/// so that is what ties the history to the domain asked for. A reader who
/// replays the records it held before with those it received has checked that
/// the later state extends the earlier one, as a consistency proof would show
/// (Section 14.1.1).
///
/// The `domain` of the records is not read. [`records_of`] chooses a domain's
/// records.
///
/// [`records_of`]: crate::records_of
///
/// # Examples
///
/// ```
/// use publet_algorithms::membership::Membership;
/// use publet_core::{Cid, HashAlg};
/// use publet_domain::{DeltaError, Generation, replay};
///
/// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
/// let root = |members: &[&str]| {
///     let members = Membership::new(members.iter().map(|m| name(m).to_string()));
///     Cid::from_digest(HashAlg::Sha2_256, &members.root()).ok_or("no digest")
/// };
/// let genesis = Generation {
///     domain: name("the domain"),
///     index: 0,
///     parent: None,
///     snapshot: root(&["one"])?,
///     added: vec![name("one")],
///     removed: vec![],
/// };
/// let next = Generation {
///     index: 1,
///     parent: Some(name("the genesis record")),
///     snapshot: root(&["one", "two"])?,
///     added: vec![name("two")],
///     ..genesis.clone()
/// };
/// let history = [
///     (name("the genesis record"), genesis),
///     (name("the next record"), next),
/// ];
///
/// // The domain's manifest names the root of the genesis here.
/// let members = replay(&history, &root(&["one"])?)?;
/// assert_eq!(members.len(), 2);
///
/// // The same history is not that of a domain whose manifest names another root.
/// let other = replay(&history, &root(&["three"])?);
/// assert!(matches!(other, Err(DeltaError::NotTheDomain { .. })));
///
/// // Nor is a history that begins after the genesis.
/// let late = replay(&history[1..], &root(&["one"])?);
/// assert_eq!(late, Err(DeltaError::NoGenesis { found: 1 }));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Complexity
///
/// Every record is applied to a copy of the membership, and its root is
/// computed. So the cost is O(r · m log m) for r records and at most m
/// members.
///
/// # Errors
///
/// Returns [`DeltaError`] if there are no records, if the first is not a
/// genesis, if a record is missing, does not name the one before it as its
/// `parent`, or declares another root than its changes give, or if no root is
/// `snapshot`.
pub fn replay(records: &[(Cid, Generation)], snapshot: &Cid) -> Result<Membership, DeltaError> {
    let Some((_, genesis)) = records.first() else {
        return Err(DeltaError::Empty);
    };
    if genesis.index != 0 || genesis.parent.is_some() {
        return Err(DeltaError::NoGenesis {
            found: genesis.index,
        });
    }
    let mut membership = Membership::new(BTreeSet::<String>::new());
    let mut before: Option<&(Cid, Generation)> = None;
    for record in records {
        if let Some((parent, previous)) = before {
            contiguous(previous.index, record.1.index)?;
            if record.1.parent.as_ref() != Some(parent) {
                return Err(DeltaError::NotFollowing {
                    index: record.1.index,
                });
            }
        }
        membership = change(&membership, std::slice::from_ref(&record.1))?;
        before = Some(record);
    }
    if !records.iter().any(|(_, r)| r.snapshot == *snapshot) {
        return Err(DeltaError::NotTheDomain {
            expected: snapshot.to_string(),
        });
    }
    Ok(membership)
}

/// Render a root for comparison and display.
///
/// # Examples
///
/// ```
/// use publet_algorithms::membership::Membership;
///
/// let root = Membership::new(["one".to_owned()]).root();
/// assert_eq!(publet_domain::hex(&root).len(), 64);
/// ```
#[must_use]
pub fn hex(root: &publet_algorithms::log::Hash) -> String {
    publet_algorithms::log::to_hex(root)
}

/// The checkpoint schedule a delta client catches up by: the generic
/// power-of-two schedule over generation numbers.
pub use publet_algorithms::log::{checkpoints, fetches_required};
