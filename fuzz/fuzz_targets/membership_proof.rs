//! Reading a peer's proof that an object is in a domain, or is not.
//!
//! Reading and checking an answer must never panic. A proof that is written
//! is read as the same proof, one that is read has one reading, and none that
//! holds says what is not so.
#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use publet_algorithms::log::Hash;
use publet_algorithms::membership::{Membership, Proof, verify};

/// The module itself, which publet-net keeps to itself.
#[path = "../../crates/publet-net/src/proof.rs"]
mod proof;

/// The members of the domain asked about.
const MEMBERS: [&str; 5] = ["a", "c", "e", "g", "i"];

type Neighbour = (u64, String, Vec<Hash>);

/// What a peer's answer starts from: text alone would hardly ever be a proof.
#[derive(Arbitrary, Debug)]
enum Answer {
    Text(Vec<u8>),
    Present(u64, Vec<Hash>, u64),
    Absent(Option<Neighbour>, Option<Neighbour>, u64),
    /// The true answer about another object.
    About(String),
}

#[derive(Arbitrary, Debug)]
struct Input {
    asked: String,
    answer: Answer,
    /// Bytes of the answer changed after that, by place.
    changes: Vec<(u16, u8)>,
}

fuzz_target!(|input: Input| {
    let members = Membership::new(MEMBERS.map(String::from));
    let root = members.root();
    let asked = input.asked.as_str();
    let write = |proof: &Proof| proof::write(asked, proof, &root).expect("a kind without words");

    let proof = match input.answer {
        Answer::Text(_) => None,
        Answer::Present(index, ref path, size) => Some(Proof::Present {
            index,
            size,
            path: path.clone(),
        }),
        Answer::Absent(ref before, ref after, size) => Some(Proof::Absent {
            before: before.clone(),
            after: after.clone(),
            size,
        }),
        Answer::About(ref other) => Some(members.prove(other)),
    };
    let mut bytes = match (&proof, input.answer) {
        (None, Answer::Text(text)) => text,
        (Some(proof), _) => {
            let written = write(proof).into_bytes();
            assert_eq!(proof::read(&written).as_ref(), Ok(proof));
            written
        }
        _ => return,
    };
    for (place, byte) in input.changes {
        let place = usize::from(place) % bytes.len().max(1);
        if let Some(changed) = bytes.get_mut(place) {
            *changed = byte;
        }
    }

    let Ok(read) = proof::read(&bytes) else {
        return;
    };
    assert_eq!(proof::read(write(&read).as_bytes()).as_ref(), Ok(&read));
    if verify(asked, &read, &root) {
        let present = matches!(read, Proof::Present { .. });
        assert_eq!(
            present,
            MEMBERS.contains(&asked),
            "a proof of what is not so"
        );
    }
});
