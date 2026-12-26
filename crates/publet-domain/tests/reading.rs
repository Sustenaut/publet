//! What is read of a domain besides its records: manifests with something
//! missing, closures, witnesses, and which records are a domain's.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_domain::{
    Manifest, ManifestError, SplitView, Witness, check_depends_closure, check_equivalence_closure,
    detect_split_views, records_of,
};
use publet_graph::{Graph, RelationKind};

fn cid(seed: &str) -> Cid {
    Cid::of(seed.as_bytes(), HashAlg::DEFAULT)
}

fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

fn build(kind: &str, fields: &[(&str, Value)]) -> (Cid, Vec<u8>) {
    let mut builder =
        Object::builder(kind, &cid("the author").to_string()).created("2026-10-05T00:00:00Z");
    for (name, value) in fields {
        builder = builder.field(name, value.clone());
    }
    let bytes = builder.build().unwrap();
    (Cid::of(&bytes, HashAlg::DEFAULT), bytes)
}

fn add(graph: &mut Graph, kind: &str, fields: &[(&str, Value)]) -> String {
    let (cid, bytes) = build(kind, fields);
    let object = Object::parse(&bytes).unwrap().verify(&cid).unwrap();
    graph.insert(&cid, object).unwrap();
    cid.to_string()
}

fn claim(graph: &mut Graph, content: &str, depends: &[&str]) -> String {
    let depends = depends.iter().map(|on| text(on)).collect();
    add(
        graph,
        "claim.prose",
        &[
            ("class", text("definitional")),
            ("lang", text("en")),
            ("content", text(content)),
            ("depends", Value::Array(depends)),
        ],
    )
}

fn manifest(fields: &[(&str, Value)]) -> Result<Manifest, ManifestError> {
    let (_, bytes) = build("domain", fields);
    Manifest::from_object(Object::parse(&bytes).unwrap().peek())
}

// covers: Manifest::from_object, Manifest, ManifestError
#[test]
fn a_manifest_needs_a_root_a_bound_and_a_size() {
    let root = ("snapshot", text(&cid("the root").to_string()));
    let (bound, size) = (("bound", Value::Uint(10)), ("size", Value::Uint(10)));
    let whole = manifest(&[root.clone(), bound.clone(), size.clone()]).unwrap();
    assert!(whole.label.is_empty() && whole.closed_under.is_empty() && whole.split_of.is_none());

    assert!(matches!(
        manifest(&[bound.clone(), size.clone()]),
        Err(ManifestError::BadField {
            field: "snapshot",
            ..
        })
    ));
    assert_eq!(
        manifest(&[root.clone(), size]),
        Err(ManifestError::MissingField { field: "bound" })
    );
    assert_eq!(
        manifest(&[root, bound, ("size", text("ten"))]),
        Err(ManifestError::MissingField { field: "size" })
    );
}

// covers: check_depends_closure
#[test]
fn a_dependency_of_a_dependency_is_required_too() {
    let mut graph = Graph::new();
    let sea = claim(&mut graph, "sea", &[]);
    let tide = claim(&mut graph, "tide", &[&sea]);
    let spring = claim(&mut graph, "spring tide", &[&tide]);

    let whole = [spring.clone(), tide.clone(), sea.clone()];
    assert_eq!(check_depends_closure(&graph, &whole), Ok(()));
    assert_eq!(
        check_depends_closure(&graph, &[spring, tide]),
        Err(ManifestError::NotClosed { cid: sea })
    );
    // Nothing can be said of what the graph does not hold.
    let unknown = [cid("not held").to_string(), "not an identifier".to_owned()];
    assert_eq!(check_depends_closure(&graph, &unknown), Ok(()));
}

// covers: check_equivalence_closure
#[test]
fn an_equivalence_is_followed_from_either_side_and_onwards() {
    let mut graph = Graph::new();
    let [one, two, three] = ["one", "two", "three"].map(|name| claim(&mut graph, name, &[]));
    for (from, to) in [(&one, &two), (&three, &two)] {
        add(
            &mut graph,
            "claim.relation",
            &[
                ("kind", text("equivalent")),
                ("from", text(from)),
                ("to", text(to)),
            ],
        );
    }
    let kind = RelationKind::Equivalent;
    let whole = [one.clone(), two.clone(), three.clone()];
    assert_eq!(check_equivalence_closure(&graph, &whole, kind), Ok(()));
    assert_eq!(
        check_equivalence_closure(&graph, &[one, two], kind),
        Err(ManifestError::NotClosed { cid: three })
    );
}

fn witness(observer: &str, domain: &str, generation: u64, root: u8) -> Witness {
    Witness {
        observer: cid(observer),
        domain: cid(domain),
        generation,
        log_root: vec![root; 32],
        observed: String::new(),
    }
}

// covers: Witness::from_object, Witness
#[test]
fn a_witness_says_what_it_saw_and_where() {
    let read = |kind: &str, value: Value| {
        let (_, bytes) = build(
            "claim.annotation",
            &[
                ("kind", text(kind)),
                ("target", text(&cid("tides").to_string())),
                ("value", value),
            ],
        );
        Witness::from_object(Object::parse(&bytes).unwrap().peek())
    };
    let root = ("log_root".to_owned(), Value::Bytes(vec![7; 32]));
    let generation = ("generation".to_owned(), Value::Uint(4));
    let whole = Value::Map(BTreeMap::from([root.clone(), generation]));

    assert_eq!(
        read("witnessed", whole.clone()),
        Some(witness("the author", "tides", 4, 7))
    );
    assert_eq!(read("remark", whole), None);
    let nowhere = Value::Map(BTreeMap::from([root]));
    assert_eq!(read("witnessed", nowhere), None);
}

// covers: detect_split_views, SplitView, Witness
#[test]
fn only_one_domain_at_one_generation_can_be_split() {
    let ada = witness("Ada", "tides", 4, 1);
    let ben = witness("Ben", "tides", 4, 2);
    let elsewhere = witness("Ben", "moons", 4, 2);
    let later = witness("Ben", "tides", 5, 2);

    assert_eq!(detect_split_views(&[ada.clone(), elsewhere, later]), []);
    assert_eq!(
        detect_split_views(&[ada.clone(), ben.clone()]),
        [SplitView {
            domain: cid("tides"),
            generation: 4,
            conflicting: vec![ada, ben],
        }]
    );
}

// covers: records_of
#[test]
fn the_records_of_a_domain_come_in_index_order() {
    let record = |domain: &str, index: u64| {
        build(
            "generation",
            &[
                ("domain", text(&cid(domain).to_string())),
                ("index", Value::Uint(index)),
            ],
        )
    };
    let (first, second) = (record("tides", 0), record("tides", 1));
    let objects = [
        second.clone(),
        record("moons", 0),
        (cid("noise"), b"not an object".to_vec()),
        first.clone(),
        second.clone(),
    ];
    assert_eq!(
        records_of(&objects, &cid("tides")),
        [first.0.clone(), second.0.clone()]
    );
}
