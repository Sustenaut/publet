//! Adapts this workspace's [`Policy`] (Cid-typed trust roots) to
//! `publet-algorithms`' generic personalized-`PageRank` propagation.
//!
//! The propagation algorithm itself lives in `publet-algorithms`: an audit
//! found it never touched `Cid` or any other publet-specific type --
//! `Policy::roots[i].key` was read as a string and never used as anything
//! more. What stays here is the boundary: converting a `Policy` into the
//! plain `Params`/`Seed` pair the generic algorithm actually needs. This
//! is the smallest possible adapter, not a reimplementation, and it is
//! also the only place in this workspace where "trust policy" (a
//! publet-specific concept) touches "weighted graph propagation" (a
//! generic one) -- exactly where the mathematics and this workspace's own
//! definitions part ways.
//!
//! Per-key normalization (every node's total conferred weight is fixed
//! regardless of how many nodes it points to) is what makes a disconnected
//! adversary subgraph worth zero at every size (R7). That property lives
//! in `publet_algorithms::propagate` now, and is exercised from here.

use publet_algorithms::propagate::{Params, Seed};

pub use publet_algorithms::propagate::{TrustEdge, Weights};

use crate::Policy;

fn params(policy: &Policy) -> Params {
    Params {
        damping: policy.damping,
        iterations: policy.iterations,
        decay_half_life_days: policy.decay_half_life_days,
    }
}

fn seeds(policy: &Policy) -> Vec<Seed> {
    policy
        .roots
        .iter()
        .map(|r| Seed {
            key: r.key.to_string(),
            weight: r.weight,
        })
        .collect()
}

/// Run the propagation from `policy`'s roots for exactly
/// `policy.iterations` rounds, and return the weight each key reached.
///
/// `edges` need not be sorted. They are grouped deterministically here. A
/// key that received no weight is absent, not zero.
///
/// # Complexity
///
/// O(K × (S + E)) for K = `policy.iterations`, S roots and E distinct
/// `(from, to)` pairs, as [`publet_algorithms::propagate::propagate`].
///
/// # Panics
///
/// As [`publet_algorithms::propagate::propagate`], which this calls: only
/// with negative weights, or when decay overflows `i128`.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg};
/// use publet_eval::{Fixed6, Policy, Root, TrustEdge, propagate};
///
/// let key = |name: &str| Cid::of(name.as_bytes(), HashAlg::DEFAULT);
/// let policy = Policy {
///     roots: vec![Root { key: key("alice"), weight: Fixed6::ONE }],
///     damping: Fixed6::from_scaled(850_000),
///     iterations: 20,
///     tau: Fixed6::from_scaled(660_000),
///     delta_max: Fixed6::from_scaled(290_000),
///     replication_floor: 2,
///     independence_distance: 2,
///     decay_half_life_days: None,
///     use_equivalence: true,
/// };
/// let edge = |from: &str, to: &str| TrustEdge {
///     from: key(from).to_string(), to: key(to).to_string(), weight: Fixed6::ONE, age_days: 0, subjects: vec![],
/// };
/// let edges = [edge("alice", "bob"), edge("bob", "carol"), edge("dave", "erin")];
///
/// let weights = propagate(&policy, &edges);
/// let weight = |name: &str| weights.get(&key(name).to_string()).copied();
/// // Weight flows from the root along edges, less at each step...
/// assert!(weight("alice") > weight("bob") && weight("bob") > weight("carol"));
/// // ...and never to keys the root has no path to.
/// assert_eq!(weight("dave"), None);
/// ```
#[must_use]
pub fn propagate(policy: &Policy, edges: &[TrustEdge]) -> Weights {
    publet_algorithms::propagate::propagate(&params(policy), &seeds(policy), edges)
}

/// Propagate trust for a target belonging to the given subjects.
///
/// An edge confined to subjects applies only when the thing being evaluated
/// is in one of them. Evaluating with no subject context therefore uses the
/// unconfined edges alone: someone who said "I trust this reference on Rust
/// terminology" has not said anything about a claim that is not one.
///
/// # Complexity
///
/// As [`propagate`], after one pass over `edges` to filter them.
///
/// # Panics
///
/// As [`propagate`].
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg};
/// use publet_eval::{Fixed6, Policy, Root, TrustEdge, propagate_within};
///
/// let key = |name: &str| Cid::of(name.as_bytes(), HashAlg::DEFAULT);
/// let policy = Policy {
///     roots: vec![Root { key: key("alice"), weight: Fixed6::ONE }],
///     damping: Fixed6::from_scaled(850_000),
///     iterations: 20,
///     tau: Fixed6::from_scaled(660_000),
///     delta_max: Fixed6::from_scaled(290_000),
///     replication_floor: 2,
///     independence_distance: 2,
///     decay_half_life_days: None,
///     use_equivalence: true,
/// };
/// let edge = |from: &str, to: &str| TrustEdge {
///     from: key(from).to_string(), to: key(to).to_string(), weight: Fixed6::ONE, age_days: 0, subjects: vec![],
/// };
/// // alice vouches for bob only on Rust terminology.
/// let edges = [TrustEdge { subjects: vec!["rust".into()], ..edge("alice", "bob") }];
/// let bob = key("bob").to_string();
///
/// assert!(propagate_within(&policy, &edges, &["rust".into()]).contains_key(&bob));
/// // On another subject, or with none, the edge does not apply.
/// assert!(!propagate_within(&policy, &edges, &["chemistry".into()]).contains_key(&bob));
/// assert!(!propagate_within(&policy, &edges, &[]).contains_key(&bob));
/// ```
#[must_use]
pub fn propagate_within(policy: &Policy, edges: &[TrustEdge], subjects: &[String]) -> Weights {
    publet_algorithms::propagate::propagate_within(&params(policy), &seeds(policy), edges, subjects)
}

/// Keys within `distance` hops of `start`, over `edges` taken as
/// undirected, for independence checks. `start` is always included.
///
/// `policy` is not read: neither its roots nor its weights change the
/// answer.
///
/// # Complexity
///
/// O(E + V) ordered-map operations for E edges and V keys within reach,
/// as [`publet_algorithms::propagate::reachable_within`].
///
/// # Examples
///
/// ```
/// use std::collections::BTreeSet;
/// use publet_core::{Cid, HashAlg};
/// use publet_eval::{Fixed6, Policy, Root, TrustEdge, reachable_within};
///
/// let key = |name: &str| Cid::of(name.as_bytes(), HashAlg::DEFAULT);
/// let policy = Policy {
///     roots: vec![Root { key: key("alice"), weight: Fixed6::ONE }],
///     damping: Fixed6::from_scaled(850_000),
///     iterations: 20,
///     tau: Fixed6::from_scaled(660_000),
///     delta_max: Fixed6::from_scaled(290_000),
///     replication_floor: 2,
///     independence_distance: 2,
///     decay_half_life_days: None,
///     use_equivalence: true,
/// };
/// let edge = |from: &str, to: &str| TrustEdge {
///     from: key(from).to_string(), to: key(to).to_string(), weight: Fixed6::ONE, age_days: 0, subjects: vec![],
/// };
/// let edges = [edge("alice", "bob"), edge("bob", "carol"), edge("carol", "dave")];
/// let bob = key("bob").to_string();
///
/// // One hop from bob, in either direction.
/// assert_eq!(
///     reachable_within(&policy, &edges, &bob, 1),
///     BTreeSet::from([key("alice").to_string(), bob.clone(), key("carol").to_string()]),
/// );
/// // Zero hops reach only `start`.
/// assert_eq!(reachable_within(&policy, &edges, &bob, 0), BTreeSet::from([bob.clone()]));
/// ```
#[must_use]
pub fn reachable_within(
    policy: &Policy,
    edges: &[TrustEdge],
    start: &str,
    distance: u32,
) -> std::collections::BTreeSet<String> {
    let _ = policy;
    publet_algorithms::propagate::reachable_within(edges, start, distance)
}
