//! Reading a domain's records, manifest and witnesses on arbitrary values, and
//! replaying the records, and checking who signed them.
//!
//! They arrive from any peer. Reading one must never panic, and a history
//! that is accepted must begin at its genesis, have no gap, and end at the
//! root its last record declares. No signature here is by a key, so a record
//! that carries one must be refused as forged, and one after those that the
//! manifest covers as vouched for by nobody.
#![no_main]

use std::collections::BTreeMap;

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use publet_core::cbor::{Value, decode};
use publet_core::{Cid, HashAlg, Object};
use publet_domain::{
    Generation, Manifest, PURPOSE, SignatureError, Witness, check_publisher, check_records,
    records_of, replay, signature_graph,
};

/// Record-shaped input, so the fuzzer reaches the rules rather than spending
/// its time on maps with no known field.
#[derive(Arbitrary, Debug)]
struct Input {
    records: Vec<Record>,
    /// A signature of this record, with this value.
    signature: Option<(u8, Vec<u8>)>,
    /// An object that is not one of the above.
    noise: Vec<u8>,
    /// Canonical CBOR for one more field, under a name these objects have.
    extra: (u8, Vec<u8>),
}

#[derive(Arbitrary, Debug)]
struct Record {
    index: u8,
    added: Vec<u8>,
    removed: Vec<(u8, u8, bool)>,
    root: Option<u8>,
    linked: bool,
}

const FIELDS: [&str; 12] = [
    "domain",
    "index",
    "parent",
    "snapshot",
    "added",
    "removed",
    "bound",
    "size",
    "closed_under",
    "kind",
    "target",
    "value",
];
const CAUSES: [&str; 4] = ["split", "tombstone", "superseded-domain", "other"];

fn name(n: u8) -> Cid {
    Cid::of(&[n], HashAlg::Sha2_256)
}

fn text(cid: &Cid) -> Value {
    Value::Text(cid.to_string())
}

fn object(
    kind: &str,
    fields: Vec<(&str, Value)>,
    extra: Option<&(&str, Value)>,
) -> Option<Vec<u8>> {
    let mut all: BTreeMap<&str, Value> = fields.into_iter().collect();
    if let Some((field, value)) = extra {
        all.insert(field, value.clone());
    }
    let mut builder = Object::builder(kind, &name(0).to_string()).created("2026-10-05T00:00:00Z");
    for (field, value) in all {
        builder = builder.field(field, value);
    }
    builder.build().ok()
}

fuzz_target!(|input: Input| {
    let extra = decode(&input.extra.1)
        .ok()
        .map(|value| (FIELDS[usize::from(input.extra.0) % FIELDS.len()], value));

    for kind in ["domain", "claim.annotation"] {
        if let Some(bytes) = object(kind, vec![("snapshot", text(&name(1)))], extra.as_ref())
            && let Ok(parsed) = Object::parse(&bytes)
        {
            let _ = Manifest::from_object(parsed.peek());
            let _ = Witness::from_object(parsed.peek());
        }
    }

    let mut members = std::collections::BTreeSet::new();
    let mut records: Vec<(Cid, Generation)> = Vec::new();
    let mut objects = vec![(name(0), input.noise.clone())];
    for record in &input.records {
        for n in &record.added {
            members.insert(name(*n).to_string());
        }
        for (n, _, _) in &record.removed {
            members.remove(&name(*n).to_string());
        }
        let root = publet_algorithms::membership::Membership::new(members.iter().cloned()).root();
        let root = Cid::from_digest(HashAlg::Sha2_256, &root).expect("a sha2-256 root");
        let removed = record.removed.iter().map(|(n, cause, accounted)| {
            let cause = CAUSES[usize::from(*cause) % CAUSES.len()];
            let mut fields = BTreeMap::from([
                ("cid".to_owned(), text(&name(*n))),
                ("cause".to_owned(), Value::Text(cause.into())),
            ]);
            if *accounted {
                fields.insert("ref".to_owned(), text(&name(9)));
            }
            Value::Map(fields)
        });
        let mut fields = vec![
            ("domain", text(&name(1))),
            ("index", Value::Uint(record.index.into())),
            ("snapshot", text(&record.root.map_or(root, name))),
            (
                "added",
                Value::Array(record.added.iter().map(|n| text(&name(*n))).collect()),
            ),
            ("removed", Value::Array(removed.collect())),
        ];
        if record.linked
            && let Some((parent, _)) = records.last()
        {
            fields.push(("parent", text(parent)));
        }
        let Some(bytes) = object("generation", fields, extra.as_ref()) else {
            return;
        };
        let Ok(parsed) = Object::parse(&bytes) else {
            return;
        };
        if let Ok(read) = Generation::from_object(parsed.peek()) {
            let cid = Cid::of(&bytes, HashAlg::Sha2_256);
            objects.push((cid.clone(), bytes));
            records.push((cid, read));
        }
    }

    let chain: Vec<Cid> = records.iter().map(|(cid, _)| cid.clone()).collect();
    let unsigned = check_records(&signature_graph(&objects), &chain);
    assert_eq!(unsigned.map(|warnings| warnings.len()), Ok(chain.len()));
    if let Some((of, value)) = &input.signature
        && let Some(target) = chain.get(usize::from(*of))
        && let Some(bytes) = object(
            "sig",
            vec![
                ("target", text(target)),
                ("alg", Value::Text(publet_core::SigAlg::DEFAULT.id().into())),
                ("value", Value::Bytes(value.clone())),
                ("purpose", Value::Text(PURPOSE.into())),
            ],
            None,
        )
    {
        objects.push((Cid::of(&bytes, HashAlg::Sha2_256), bytes));
        let forged = check_records(&signature_graph(&objects), &chain);
        assert!(
            matches!(forged, Err(SignatureError::Forged { .. })),
            "a signature by nobody was accepted: {forged:?}"
        );
    }
    assert!(records_of(&objects, &name(1)).len() <= chain.len());

    let (Some((_, first)), Some((_, last))) = (records.first(), records.last()) else {
        return;
    };
    // A manifest that names the first root covers the first record alone.
    let vouched = check_publisher(
        &signature_graph(&objects),
        &name(0),
        &first.snapshot,
        &records,
    );
    assert_eq!(
        vouched.is_ok(),
        records.len() == 1,
        "a record that nobody vouches for was accepted: {vouched:?}"
    );
    if let Ok(result) = replay(&records, &last.snapshot) {
        assert!(
            (0u64..).zip(&records).all(|(n, (_, r))| r.index == n),
            "a gap was accepted"
        );
        let root = Cid::from_digest(HashAlg::Sha2_256, &result.root());
        assert_eq!(
            root.as_ref(),
            Some(&last.snapshot),
            "another root was accepted"
        );
    }
});
