//! A domain's history, over many random ones: what an honest publisher
//! records is taken in, and what a peer changes is refused.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use std::collections::BTreeSet;

use proptest::prelude::*;
use publet_algorithms::membership::Membership;
use publet_core::{Cid, HashAlg};
use publet_domain::{Generation, Removal, RemovalCause, apply, replay};

fn cid(seed: &str) -> Cid {
    Cid::of(seed.as_bytes(), HashAlg::Sha2_256)
}

fn members(of: &BTreeSet<u8>) -> Membership {
    Membership::new(of.iter().map(|n| cid(&n.to_string()).to_string()))
}

/// The record that takes a domain from one membership to the next.
fn record(index: u64, before: &BTreeSet<u8>, after: &BTreeSet<u8>) -> Generation {
    Generation {
        domain: cid("the domain"),
        index,
        parent: index.checked_sub(1).map(|n| cid(&format!("record {n}"))),
        snapshot: Cid::from_digest(HashAlg::Sha2_256, &members(after).root()).unwrap(),
        added: after
            .difference(before)
            .map(|n| cid(&n.to_string()))
            .collect(),
        removed: before
            .difference(after)
            .map(|n| Removal {
                cid: cid(&n.to_string()),
                cause: RemovalCause::Tombstone,
                reference: cid("a tombstone"),
            })
            .collect(),
    }
}

/// The memberships a domain went through, and the records of them.
fn history() -> impl Strategy<Value = (Vec<BTreeSet<u8>>, Vec<(Cid, Generation)>)> {
    prop::collection::vec(prop::collection::btree_set(0u8..20, 0..8), 1..12).prop_map(|states| {
        let mut before = BTreeSet::new();
        let mut records = Vec::new();
        for (index, after) in (0u64..).zip(&states) {
            records.push((
                cid(&format!("record {index}")),
                record(index, &before, after),
            ));
            before.clone_from(after);
        }
        (states, records)
    })
}

proptest! {
    // covers: replay
    #[test]
    fn a_whole_history_gives_its_last_membership((states, records) in history(), named in any::<prop::sample::Index>()) {
        // The manifest may name the root of any of the generations.
        let snapshot = &records[named.index(records.len())].1.snapshot;
        prop_assert_eq!(replay(&records, snapshot).unwrap(), members(states.last().unwrap()));
    }

    // covers: apply, replay
    #[test]
    fn a_history_taken_in_two_parts_gives_the_same((states, records) in history(), at in any::<prop::sample::Index>()) {
        let at = at.index(records.len());
        let held = replay(&records[..=at], &records[0].1.snapshot).unwrap();
        let later: Vec<Generation> = records[at + 1..].iter().map(|(_, r)| r.clone()).collect();
        if later.is_empty() {
            prop_assert_eq!(held, members(states.last().unwrap()));
        } else {
            let index = u64::try_from(at).unwrap();
            prop_assert_eq!(apply(&held, index, &later).unwrap(), members(states.last().unwrap()));
        }
    }

    // covers: replay
    #[test]
    fn a_history_with_a_record_left_out_is_refused((_, mut records) in history(), out in any::<prop::sample::Index>()) {
        prop_assume!(records.len() > 1);
        // Without its last record a history is a shorter one, and whole.
        records.remove(out.index(records.len() - 1));
        let snapshot = records.last().unwrap().1.snapshot.clone();
        prop_assert!(replay(&records, &snapshot).is_err());
    }

    // covers: replay
    #[test]
    fn a_record_that_adds_a_stranger_is_refused((_, mut records) in history(), at in any::<prop::sample::Index>()) {
        let at = at.index(records.len());
        records[at].1.added.push(cid("a stranger"));
        let snapshot = records[0].1.snapshot.clone();
        prop_assert!(replay(&records, &snapshot).is_err());
    }

    // covers: Generation::check_against
    #[test]
    fn a_record_that_hides_a_removal_is_malformed(before in prop::collection::btree_set(0u8..20, 1..8), after in prop::collection::btree_set(0u8..20, 0..8)) {
        let mut hiding = record(1, &before, &after);
        hiding.check_against(&members(&before), &members(&after)).unwrap();
        prop_assume!(hiding.removed.pop().is_some());
        prop_assert!(hiding.check_against(&members(&before), &members(&after)).is_err());
    }
}
