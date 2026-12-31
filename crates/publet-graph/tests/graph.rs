//! Graph behaviour over a fixture reproducing Appendix A of the
//! specification, plus the rules Section 5.2 and Section 6 require.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_graph::{Class, Graph, GraphError, Lineage, RelationKind, compare};

/// Build an object and return it with its identifier.
fn build(kind: &str, author: &str, created: &str, fields: &[(&str, Value)]) -> (Cid, Vec<u8>) {
    let mut builder = Object::builder(kind, author).created(created);
    for (k, v) in fields {
        builder = builder.field(k, v.clone());
    }
    let bytes = builder.build().expect("object builds");
    (Cid::of(&bytes, HashAlg::Sha2_256), bytes)
}

fn author(seed: &str) -> String {
    Cid::of(seed.as_bytes(), HashAlg::Sha2_256).to_string()
}

fn add(graph: &mut Graph, cid: &Cid, bytes: &[u8]) -> Result<(), GraphError> {
    let verified = Object::parse(bytes).unwrap().verify(cid).unwrap();
    graph.insert(cid, verified)
}

fn claim(
    author_key: &str,
    created: &str,
    class: &str,
    content: &str,
    depends: &[&Cid],
) -> (Cid, Vec<u8>) {
    let deps = Value::Array(depends.iter().map(|c| Value::Text(c.to_string())).collect());
    let mut fields = vec![
        ("class", Value::Text(class.into())),
        ("lang", Value::Text("en".into())),
        ("content", Value::Text(content.into())),
        ("depends", deps),
    ];
    // Section 5.5: an empirical claim must name a method others can execute.
    if class == "empirical" {
        let mut entry = std::collections::BTreeMap::new();
        entry.insert("kind".to_owned(), Value::Text("claim".into()));
        entry.insert("role".to_owned(), Value::Text("method".into()));
        entry.insert(
            "ref".to_owned(),
            Value::Text(Cid::of(b"a method claim", HashAlg::Sha2_256).to_string()),
        );
        fields.push(("evidence", Value::Array(vec![Value::Map(entry)])));
    }
    build("claim.prose", author_key, created, &fields)
}

fn relation(author_key: &str, created: &str, kind: &str, from: &Cid, to: &Cid) -> (Cid, Vec<u8>) {
    build(
        "claim.relation",
        author_key,
        created,
        &[
            ("kind", Value::Text(kind.into())),
            ("from", Value::Text(from.to_string())),
            ("to", Value::Text(to.to_string())),
        ],
    )
}

fn verdict(author_key: &str, target: &Cid, aspect: Option<&str>) -> (Cid, Vec<u8>) {
    let mut fields = vec![
        ("kind", Value::Text("verdict".into())),
        ("target", Value::Text(target.to_string())),
    ];
    if let Some(a) = aspect {
        fields.push(("aspect", Value::Text(a.into())));
    }
    build(
        "claim.annotation",
        author_key,
        "2026-09-12T12:00:00Z",
        &fields,
    )
}

/// A `claim.annotation` of the given `kind`, targeting `target`, whose
/// `value` map holds the given string fields -- the shape `usage`,
/// `tagged` and `classifies` annotations share.
fn annotation(
    author_key: &str,
    created: &str,
    kind: &str,
    target: &Cid,
    value_fields: &[(&str, &str)],
) -> (Cid, Vec<u8>) {
    let mut value = std::collections::BTreeMap::new();
    for (k, v) in value_fields {
        value.insert((*k).to_owned(), Value::Text((*v).to_owned()));
    }
    build(
        "claim.annotation",
        author_key,
        created,
        &[
            ("kind", Value::Text(kind.into())),
            ("target", Value::Text(target.to_string())),
            ("value", Value::Map(value)),
        ],
    )
}

#[test]
fn appendix_a_lineage_and_translation() {
    let ka = author("K_a");
    let kc = author("K_c");
    let mut g = Graph::new();

    // A.2: K_a publishes P1.
    let (p1, p1b) = claim(
        &ka,
        "2026-09-12T10:00:00Z",
        "empirical",
        "relapse fell",
        &[],
    );
    add(&mut g, &p1, &p1b).unwrap();

    // A.4: K_c translates it.
    let (p3, p3b) = claim(&kc, "2026-09-12T10:05:00Z", "empirical", "rechute", &[]);
    add(&mut g, &p3, &p3b).unwrap();
    let (tr, trb) = relation(&kc, "2026-09-12T10:05:01Z", "translates", &p3, &p1);
    add(&mut g, &tr, &trb).unwrap();

    // A.5: K_a supersedes P1 with P4, authoritative because K_a signed both.
    let (p4, p4b) = claim(
        &ka,
        "2026-09-12T11:00:00Z",
        "empirical",
        "subgroup only",
        &[],
    );
    add(&mut g, &p4, &p4b).unwrap();
    let (sup, supb) = relation(&ka, "2026-09-12T11:00:01Z", "supersedes", &p4, &p1);
    add(&mut g, &sup, &supb).unwrap();

    let lineage = g.lineage(&p1, Lineage::Authoritative);
    assert_eq!(lineage.genesis, p1, "P1 is the genesis");
    assert_eq!(lineage.members, vec![p1.clone(), p4.clone()]);
    assert_eq!(lineage.heads, vec![p4.clone()]);
    assert!(!lineage.is_branched());

    // The translation still points at the exact state it was authored
    // against; staleness is computed, not stored.
    assert_eq!(g.out(RelationKind::Translates, &p3), vec![p1.to_string()]);
    assert_eq!(
        g.incoming(RelationKind::Translates, &p1),
        vec![p3.to_string()]
    );
}

#[test]
fn third_party_supersession_is_not_authoritative() {
    let ka = author("K_a");
    let kb = author("K_b");
    let mut g = Graph::new();

    let (p1, p1b) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "original", &[]);
    add(&mut g, &p1, &p1b).unwrap();
    let (p2, p2b) = claim(&kb, "2026-09-12T10:30:00Z", "empirical", "proposal", &[]);
    add(&mut g, &p2, &p2b).unwrap();
    // K_b proposes to replace K_a's claim: a proposal, not a revision.
    let (r, rb) = relation(&kb, "2026-09-12T10:30:01Z", "supersedes", &p2, &p1);
    add(&mut g, &r, &rb).unwrap();

    let authoritative = g.lineage(&p1, Lineage::Authoritative);
    assert_eq!(
        authoritative.members,
        vec![p1.clone()],
        "a third party's proposal is not the author's revision history"
    );

    let full = g.lineage(&p1, Lineage::Full);
    assert_eq!(full.members, vec![p1.clone(), p2.clone()]);
}

#[test]
fn branching_lineage_reports_several_heads() {
    let ka = author("K_a");
    let mut g = Graph::new();
    let (p1, p1b) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "base", &[]);
    add(&mut g, &p1, &p1b).unwrap();
    for (n, when) in [("a", "2026-09-12T11:00:00Z"), ("b", "2026-09-12T11:30:00Z")] {
        let (p, pb) = claim(&ka, when, "empirical", n, &[]);
        add(&mut g, &p, &pb).unwrap();
        let (r, rb) = relation(&ka, when, "supersedes", &p, &p1);
        add(&mut g, &r, &rb).unwrap();
    }
    let lineage = g.lineage(&p1, Lineage::Authoritative);
    assert_eq!(lineage.heads.len(), 2, "both successors are heads");
    assert!(lineage.is_branched());
}

#[test]
fn acyclic_kinds_reject_cycle_closing_edges() {
    for kind in ["supersedes", "depends", "derived-from"] {
        let ka = author("K_a");
        let mut g = Graph::new();
        let (a, ab) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "a", &[]);
        let (b, bb) = claim(&ka, "2026-09-12T10:00:01Z", "empirical", "b", &[]);
        add(&mut g, &a, &ab).unwrap();
        add(&mut g, &b, &bb).unwrap();

        let (r1, r1b) = relation(&ka, "2026-09-12T10:01:00Z", kind, &a, &b);
        add(&mut g, &r1, &r1b).unwrap();

        let (r2, r2b) = relation(&ka, "2026-09-12T10:02:00Z", kind, &b, &a);
        let err = add(&mut g, &r2, &r2b).unwrap_err();
        assert!(
            matches!(err, GraphError::CycleClosing { .. }),
            "{kind} must reject a cycle, got {err:?}"
        );
    }
}

#[test]
fn cyclic_kinds_permit_cycles() {
    // Section 6: mutual dispute is ordinary disagreement, not an error.
    let ka = author("K_a");
    let mut g = Graph::new();
    let (a, ab) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "a", &[]);
    let (b, bb) = claim(&ka, "2026-09-12T10:00:01Z", "empirical", "b", &[]);
    add(&mut g, &a, &ab).unwrap();
    add(&mut g, &b, &bb).unwrap();

    for (from, to, when) in [(&a, &b, "10:01:00"), (&b, &a, "10:02:00")] {
        let (r, rb) = relation(&ka, &format!("2026-09-12T{when}Z"), "disputes", from, to);
        add(&mut g, &r, &rb).expect("mutual dispute is permitted");
    }
    assert_eq!(g.incoming(RelationKind::Disputes, &a), vec![b.to_string()]);
}

#[test]
fn self_edges_of_acyclic_kinds_are_rejected() {
    let ka = author("K_a");
    let mut g = Graph::new();
    let (a, ab) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "a", &[]);
    add(&mut g, &a, &ab).unwrap();
    let (r, rb) = relation(&ka, "2026-09-12T10:01:00Z", "supersedes", &a, &a);
    assert!(matches!(
        add(&mut g, &r, &rb).unwrap_err(),
        GraphError::CycleClosing { .. }
    ));
}

#[test]
fn verdicts_are_refused_on_classes_that_are_not_truth_apt() {
    for class in ["definitional", "normative", "expressive"] {
        let ka = author("K_a");
        let mut g = Graph::new();
        let (p, pb) = claim(&ka, "2026-09-12T10:00:00Z", class, "term: meaning", &[]);
        add(&mut g, &p, &pb).unwrap();
        let (v, vb) = verdict(&ka, &p, None);
        let err = add(&mut g, &v, &vb).unwrap_err();
        assert!(
            matches!(err, GraphError::VerdictOnNonTruthApt { .. }),
            "{class} must refuse a verdict, got {err:?}"
        );
    }
}

#[test]
fn verdicts_on_provenance_classes_must_name_provenance() {
    for class in ["attributive", "archival"] {
        let ka = author("K_a");
        let mut g = Graph::new();
        let (p, pb) = claim(&ka, "2026-09-12T10:00:00Z", class, "X said Y", &[]);
        add(&mut g, &p, &pb).unwrap();

        let (bad, badb) = verdict(&ka, &p, Some("effect-size"));
        assert!(matches!(
            add(&mut g, &bad, &badb).unwrap_err(),
            GraphError::VerdictAspectNotProvenance { .. }
        ));

        let (good, goodb) = verdict(&ka, &p, Some("provenance"));
        add(&mut g, &good, &goodb).expect("provenance verdicts are permitted");
    }
}

#[test]
fn verdicts_are_permitted_on_truth_apt_classes() {
    for class in ["formal", "empirical", "procedural"] {
        let ka = author("K_a");
        let mut g = Graph::new();
        let (p, pb) = claim(&ka, "2026-09-12T10:00:00Z", class, "a claim", &[]);
        add(&mut g, &p, &pb).unwrap();
        let (v, vb) = verdict(&ka, &p, None);
        add(&mut g, &v, &vb).expect("truth-apt classes accept verdicts");
    }
}

#[test]
fn dependency_closure_is_transitive() {
    let ka = author("K_a");
    let mut g = Graph::new();
    let (d1, d1b) = claim(
        &ka,
        "2026-09-12T09:00:00Z",
        "definitional",
        "relapse: a return",
        &[],
    );
    add(&mut g, &d1, &d1b).unwrap();
    let (d2, d2b) = claim(
        &ka,
        "2026-09-12T09:01:00Z",
        "definitional",
        "return: coming back",
        &[&d1],
    );
    add(&mut g, &d2, &d2b).unwrap();
    let (p, pb) = claim(
        &ka,
        "2026-09-12T10:00:00Z",
        "empirical",
        "rates fell",
        &[&d2],
    );
    add(&mut g, &p, &pb).unwrap();

    let mut closure = g.depends_closure(&p).unwrap();
    closure.sort_by_key(ToString::to_string);
    let mut expected = vec![d1, d2];
    expected.sort_by_key(ToString::to_string);
    assert_eq!(closure, expected);
}

#[test]
fn divergence_and_staleness_are_reported_separately() {
    let ka = author("K_a");
    let kb = author("K_b");
    let mut g = Graph::new();
    let always = |_: &Cid| true;

    // One lineage: "heritability" defined, then superseded.
    let (h1, h1b) = claim(
        &ka,
        "2026-09-12T08:00:00Z",
        "definitional",
        "heritability: proportion of variance attributable to genotype",
        &[],
    );
    add(&mut g, &h1, &h1b).unwrap();
    let (h2, h2b) = claim(
        &ka,
        "2026-09-12T08:30:00Z",
        "definitional",
        "heritability: narrow-sense proportion of additive genetic variance",
        &[],
    );
    add(&mut g, &h2, &h2b).unwrap();
    let (hs, hsb) = relation(&ka, "2026-09-12T08:30:01Z", "supersedes", &h2, &h1);
    add(&mut g, &hs, &hsb).unwrap();

    // Two unrelated lineages for "theory".
    let (t1, t1b) = claim(
        &ka,
        "2026-09-12T08:00:00Z",
        "definitional",
        "theory (mathematics): a set of sentences closed under entailment",
        &[],
    );
    add(&mut g, &t1, &t1b).unwrap();
    let (t2, t2b) = claim(
        &kb,
        "2026-09-12T08:00:00Z",
        "definitional",
        "theory (ordinary speech): a conjecture",
        &[],
    );
    add(&mut g, &t2, &t2b).unwrap();

    // Two claims: one on the old heritability generation and mathematics'
    // theory, the other on the new generation and ordinary speech's theory.
    let (left, leftb) = claim(
        &ka,
        "2026-09-12T10:00:00Z",
        "empirical",
        "claim L",
        &[&h1, &t1],
    );
    add(&mut g, &left, &leftb).unwrap();
    let (right, rightb) = claim(
        &kb,
        "2026-09-12T10:00:00Z",
        "empirical",
        "claim R",
        &[&h2, &t2],
    );
    add(&mut g, &right, &rightb).unwrap();

    let result = compare(&g, &left, &right, &always).unwrap();

    let stale: Vec<&str> = result.stale.iter().map(|c| c.term.as_str()).collect();
    let divergent: Vec<&str> = result.divergent.iter().map(|c| c.term.as_str()).collect();

    assert_eq!(
        stale,
        vec!["heritability"],
        "same genesis, different generation: staleness, not divergence"
    );
    assert_eq!(
        divergent,
        vec!["theory"],
        "no common genesis: two concepts sharing a word"
    );
}

#[test]
fn a_trusted_equivalence_removes_a_conflict() {
    let ka = author("K_a");
    let mut g = Graph::new();
    let (d1, d1b) = claim(
        &ka,
        "2026-09-12T08:00:00Z",
        "definitional",
        "x: one meaning",
        &[],
    );
    let (d2, d2b) = claim(
        &ka,
        "2026-09-12T08:00:01Z",
        "definitional",
        "x: the same thing",
        &[],
    );
    add(&mut g, &d1, &d1b).unwrap();
    add(&mut g, &d2, &d2b).unwrap();
    let (l, lb) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "L", &[&d1]);
    let (r, rb) = claim(&ka, "2026-09-12T10:00:01Z", "empirical", "R", &[&d2]);
    add(&mut g, &l, &lb).unwrap();
    add(&mut g, &r, &rb).unwrap();

    let none = |_: &Cid| false;
    assert_eq!(compare(&g, &l, &r, &none).unwrap().divergent.len(), 1);

    let (eq, eqb) = relation(&ka, "2026-09-12T10:05:00Z", "equivalent", &d1, &d2);
    add(&mut g, &eq, &eqb).unwrap();

    let all = |_: &Cid| true;
    assert!(
        compare(&g, &l, &r, &all).unwrap().is_empty(),
        "a trusted equivalence means the parties are not disagreeing"
    );
    assert_eq!(
        compare(&g, &l, &r, &none).unwrap().divergent.len(),
        1,
        "and an untrusted one does not"
    );
}

#[test]
fn class_rules_survive_out_of_order_insertion() {
    // The annotation arrives before its target, so the rule cannot be
    // checked on insert; `validate` catches it once the graph is loaded.
    let ka = author("K_a");
    let mut g = Graph::new();
    let (p, pb) = claim(&ka, "2026-09-12T10:00:00Z", "normative", "should fund", &[]);
    let (v, vb) = verdict(&ka, &p, None);
    add(&mut g, &v, &vb).expect("target not yet present");
    add(&mut g, &p, &pb).unwrap();
    assert!(matches!(
        g.validate().unwrap_err(),
        GraphError::VerdictOnNonTruthApt { .. }
    ));
}

#[test]
fn a_published_flag_is_performative_and_takes_no_verdict() {
    // Publishing a record is an act (Section 7.1): saying it does it, so
    // there is nothing in it to affirm or deny.
    let ka = author("K_a");
    let mut g = Graph::new();
    let (p, pb) = claim(&ka, "2026-09-12T10:00:00Z", "empirical", "measured", &[]);
    add(&mut g, &p, &pb).unwrap();
    let (flag, flagb) = annotation(&ka, "2026-09-12T10:01:00Z", "published", &p, &[]);
    add(&mut g, &flag, &flagb).unwrap();
    let (v, vb) = verdict(&ka, &flag, None);
    assert!(matches!(
        add(&mut g, &v, &vb).unwrap_err(),
        GraphError::VerdictOnNonTruthApt {
            class: "performative"
        }
    ));
}

#[test]
fn class_identifiers_round_trip() {
    for id in [
        "formal",
        "empirical",
        "attributive",
        "definitional",
        "normative",
        "expressive",
        "archival",
        "procedural",
    ] {
        assert_eq!(Class::from_id(id).unwrap().id(), id);
    }
    assert!(Class::from_id("invented").is_none());
}

/// Section 6: a relation is a claim, so annotating one is ordinary -- it
/// is how a constative relation gets its evidence, and the whole
/// implements-with-evidence structure rests on it being allowed.
#[test]
fn a_constative_relation_may_be_judged() {
    let kc = author("K_c");
    let (p1, p1b) = claim(&kc, "2026-09-12T10:00:00Z", "definitional", "a term", &[]);
    let (p2, p2b) = claim(&kc, "2026-09-12T10:01:00Z", "formal", "a statement", &[]);
    let (r, rb) = relation(&kc, "2026-09-12T10:02:00Z", "implements", &p2, &p1);
    let (v, vb) = verdict(&kc, &r, None);

    let mut graph = Graph::new();
    for (cid, bytes) in [(&p1, &p1b), (&p2, &p2b), (&r, &rb), (&v, &vb)] {
        let object = Object::parse(bytes).unwrap().verify(cid).unwrap();
        graph.insert(cid, object).unwrap();
    }
    graph.validate().unwrap();
}

/// Asserting `retracts` performs an act rather than describing one, so
/// there is nothing in it to affirm or deny.
#[test]
fn a_performative_relation_may_not_be_judged() {
    let kc = author("K_c");
    let (p1, p1b) = claim(&kc, "2026-09-12T10:00:00Z", "empirical", "a reading", &[]);
    let (p2, p2b) = claim(&kc, "2026-09-12T10:01:00Z", "empirical", "a rereading", &[]);
    let (r, rb) = relation(&kc, "2026-09-12T10:02:00Z", "retracts", &p2, &p1);
    let (v, vb) = verdict(&kc, &r, None);

    let mut graph = Graph::new();
    for (cid, bytes) in [(&p1, &p1b), (&p2, &p2b), (&r, &rb)] {
        let object = Object::parse(bytes).unwrap().verify(cid).unwrap();
        graph.insert(cid, object).unwrap();
    }
    let object = Object::parse(&vb).unwrap().verify(&v).unwrap();
    assert!(graph.insert(&v, object).is_err());
}

/// The same rule must hold when the verdict is loaded before the relation
/// it targets, which `insert` cannot catch on its own.
#[test]
fn a_judgement_arriving_before_its_target_is_still_caught() {
    let kc = author("K_c");
    let (p1, p1b) = claim(&kc, "2026-09-12T10:00:00Z", "empirical", "a reading", &[]);
    let (p2, p2b) = claim(&kc, "2026-09-12T10:01:00Z", "empirical", "a rereading", &[]);
    let (r, rb) = relation(&kc, "2026-09-12T10:02:00Z", "supersedes", &p2, &p1);
    let (v, vb) = verdict(&kc, &r, None);

    let mut graph = Graph::new();
    for (cid, bytes) in [(&v, &vb), (&p1, &p1b), (&p2, &p2b), (&r, &rb)] {
        let object = Object::parse(bytes).unwrap().verify(cid).unwrap();
        let _ = graph.insert(cid, object);
    }
    assert!(graph.validate().is_err());
}

/// Section 5.2 now governs every grammar through one rule. A verdict on an
/// annotation that performs a judgement is the same category error as a
/// verdict on a `normative` claim, and is refused by the same check.
#[test]
fn a_verdict_on_a_judgement_is_refused() {
    let kc = author("K_c");
    let (p1, p1b) = claim(&kc, "2026-09-12T10:00:00Z", "empirical", "a reading", &[]);
    let (v1, v1b) = verdict(&kc, &p1, None);
    // A verdict targeting that verdict: `verdict` is a performative kind.
    let (v2, v2b) = verdict(&kc, &v1, None);

    let mut graph = Graph::new();
    for (cid, bytes) in [(&p1, &p1b), (&v1, &v1b)] {
        let object = Object::parse(bytes).unwrap().verify(cid).unwrap();
        graph.insert(cid, object).unwrap();
    }
    let object = Object::parse(&v2b).unwrap().verify(&v2).unwrap();
    assert!(graph.insert(&v2, object).is_err());
}

/// The converse: an annotation that reports something observable can be
/// contradicted, because `reproduction` is an `empirical` kind.
#[test]
fn a_verdict_on_a_reported_observation_is_permitted() {
    let kc = author("K_c");
    let (p1, p1b) = claim(&kc, "2026-09-12T10:00:00Z", "empirical", "a reading", &[]);
    let (r, rb) = build(
        "claim.annotation",
        &kc,
        "2026-09-12T11:00:00Z",
        &[
            ("kind", Value::Text("settled".into())),
            ("target", Value::Text(p1.to_string())),
        ],
    );
    let (v, vb) = verdict(&kc, &r, None);

    let mut graph = Graph::new();
    for (cid, bytes) in [(&p1, &p1b), (&r, &rb), (&v, &vb)] {
        let object = Object::parse(bytes).unwrap().verify(cid).unwrap();
        graph.insert(cid, object).unwrap();
    }
    graph.validate().unwrap();
}

/// `is_retracted` is felicitous only when the `retracts` relation's `from`
/// endpoint shares an author with the object it names (Section 6.2) --
/// checked directly here, and through each query method below.
#[test]
fn is_retracted_reports_felicitous_retraction_only() {
    let kc = author("K_c");
    let ke = author("K_e");
    let mut graph = Graph::new();

    let (target, target_b) = claim(&kc, "2026-09-12T10:00:00Z", "empirical", "a reading", &[]);
    // The `from` endpoint: a second object signed by the same key as the
    // target, which is what the felicity condition actually checks.
    let (own_act, own_act_b) = claim(&kc, "2026-09-12T10:01:00Z", "empirical", "a note", &[]);
    let (retraction, retraction_b) =
        relation(&kc, "2026-09-12T10:02:00Z", "retracts", &own_act, &target);
    for (cid, bytes) in [
        (&target, &target_b),
        (&own_act, &own_act_b),
        (&retraction, &retraction_b),
    ] {
        add(&mut graph, cid, bytes).unwrap();
    }
    assert!(graph.is_retracted(&target));

    let (other_target, other_target_b) = claim(
        &kc,
        "2026-09-12T10:03:00Z",
        "empirical",
        "another reading",
        &[],
    );
    // A third party's own object as `from` never carries the target's
    // author, so the relation can be filed but never takes effect.
    let (foreign_act, foreign_act_b) = claim(
        &ke,
        "2026-09-12T10:04:00Z",
        "empirical",
        "a stranger's note",
        &[],
    );
    let (foreign_retraction, foreign_retraction_b) = relation(
        &ke,
        "2026-09-12T10:05:00Z",
        "retracts",
        &foreign_act,
        &other_target,
    );
    for (cid, bytes) in [
        (&other_target, &other_target_b),
        (&foreign_act, &foreign_act_b),
        (&foreign_retraction, &foreign_retraction_b),
    ] {
        add(&mut graph, cid, bytes).unwrap();
    }
    assert!(!graph.is_retracted(&other_target));
}

/// `tags_of` (Section 9.1) excludes a tag felicitously retracted, and
/// keeps a tag whose retraction was filed by an unrelated key.
#[test]
fn tags_of_excludes_only_felicitously_retracted_tags() {
    let kc = author("K_c");
    let ke = author("K_e");
    let mut graph = Graph::new();

    let (target, target_b) = claim(&kc, "2026-09-12T10:00:00Z", "empirical", "a reading", &[]);
    add(&mut graph, &target, &target_b).unwrap();

    let (old_tag, old_tag_b) = annotation(
        &kc,
        "2026-09-12T10:01:00Z",
        "tagged",
        &target,
        &[("tag", "old-tag")],
    );
    let (new_tag, new_tag_b) = annotation(
        &kc,
        "2026-09-12T10:02:00Z",
        "tagged",
        &target,
        &[("tag", "new-tag")],
    );
    // K_c's own tag, which K_e will (unsuccessfully) try to retract.
    let (stray_tag, stray_tag_b) = annotation(
        &kc,
        "2026-09-12T10:03:00Z",
        "tagged",
        &target,
        &[("tag", "stray-tag")],
    );
    let (own_act, own_act_b) = claim(&kc, "2026-09-12T10:04:00Z", "empirical", "a note", &[]);
    let (retract_old, retract_old_b) =
        relation(&kc, "2026-09-12T10:05:00Z", "retracts", &own_act, &old_tag);
    // K_e cannot retract K_c's tag: only the annotation's own author can.
    let (foreign_act, foreign_act_b) = claim(
        &ke,
        "2026-09-12T10:06:00Z",
        "empirical",
        "a stranger's note",
        &[],
    );
    let (retract_stray, retract_stray_b) = relation(
        &ke,
        "2026-09-12T10:07:00Z",
        "retracts",
        &foreign_act,
        &stray_tag,
    );

    for (cid, bytes) in [
        (&old_tag, &old_tag_b),
        (&new_tag, &new_tag_b),
        (&stray_tag, &stray_tag_b),
        (&own_act, &own_act_b),
        (&retract_old, &retract_old_b),
        (&foreign_act, &foreign_act_b),
        (&retract_stray, &retract_stray_b),
    ] {
        add(&mut graph, cid, bytes).unwrap();
    }

    let mut tags = graph.tags_of(&target);
    tags.sort();
    assert_eq!(tags, vec!["new-tag".to_owned(), "stray-tag".to_owned()]);
}

/// `usage_of` (Section 5.2) excludes a citation felicitously retracted.
#[test]
fn usage_of_excludes_retracted_citations() {
    let kc = author("K_c");
    let mut graph = Graph::new();

    let (target, target_b) = claim(&kc, "2026-09-12T10:00:00Z", "definitional", "a term", &[]);
    add(&mut graph, &target, &target_b).unwrap();

    let (old_usage, old_usage_b) = annotation(
        &kc,
        "2026-09-12T10:01:00Z",
        "usage",
        &target,
        &[("source", "Old Source"), ("locator", "p.1")],
    );
    let (new_usage, new_usage_b) = annotation(
        &kc,
        "2026-09-12T10:02:00Z",
        "usage",
        &target,
        &[("source", "New Source"), ("locator", "p.2")],
    );
    let (own_act, own_act_b) = claim(&kc, "2026-09-12T10:03:00Z", "empirical", "a note", &[]);
    let (retract_old, retract_old_b) = relation(
        &kc,
        "2026-09-12T10:04:00Z",
        "retracts",
        &own_act,
        &old_usage,
    );

    for (cid, bytes) in [
        (&old_usage, &old_usage_b),
        (&new_usage, &new_usage_b),
        (&own_act, &own_act_b),
        (&retract_old, &retract_old_b),
    ] {
        add(&mut graph, cid, bytes).unwrap();
    }

    assert_eq!(
        graph.usage_of(&target),
        vec![("New Source".to_owned(), "p.2".to_owned())]
    );
}

/// `subjects_of` and `classified_under` (Section 9.1) both exclude a
/// `classifies` membership felicitously retracted.
#[test]
fn classification_queries_exclude_retracted_memberships() {
    let kc = author("K_c");
    let mut graph = Graph::new();

    let (retracted_member, retracted_member_b) =
        claim(&kc, "2026-09-12T10:00:00Z", "empirical", "item a", &[]);
    let (current_member, current_member_b) =
        claim(&kc, "2026-09-12T10:01:00Z", "empirical", "item b", &[]);
    let subject = Cid::of(b"a shared subject", HashAlg::Sha2_256);
    add(&mut graph, &retracted_member, &retracted_member_b).unwrap();
    add(&mut graph, &current_member, &current_member_b).unwrap();

    let (retracted_class, retracted_class_b) = annotation(
        &kc,
        "2026-09-12T10:02:00Z",
        "classifies",
        &retracted_member,
        &[("subject", &subject.to_string())],
    );
    let (current_class, current_class_b) = annotation(
        &kc,
        "2026-09-12T10:03:00Z",
        "classifies",
        &current_member,
        &[("subject", &subject.to_string())],
    );
    let (own_act, own_act_b) = claim(&kc, "2026-09-12T10:04:00Z", "empirical", "a note", &[]);
    let (retraction, retraction_b) = relation(
        &kc,
        "2026-09-12T10:05:00Z",
        "retracts",
        &own_act,
        &retracted_class,
    );

    for (cid, bytes) in [
        (&retracted_class, &retracted_class_b),
        (&current_class, &current_class_b),
        (&own_act, &own_act_b),
        (&retraction, &retraction_b),
    ] {
        add(&mut graph, cid, bytes).unwrap();
    }

    assert!(graph.subjects_of(&retracted_member).is_empty());
    assert_eq!(
        graph.subjects_of(&current_member),
        vec![subject.to_string()]
    );
    assert_eq!(
        graph.classified_under(&subject),
        vec![current_member.to_string()]
    );
}

/// A `delegates` relation from `from_key` to `to_key`, with the given
/// `aspect` and optional `effective`.
fn delegation(
    author_key: &str,
    from_key: &str,
    to_key: &str,
    aspect: &str,
    effective: Option<&str>,
) -> (Cid, Vec<u8>) {
    let mut fields = vec![
        ("kind", Value::Text("delegates".into())),
        ("from", Value::Text(from_key.into())),
        ("to", Value::Text(to_key.into())),
        ("aspect", Value::Text(aspect.into())),
    ];
    if let Some(e) = effective {
        fields.push(("effective", Value::Text(e.into())));
    }
    build(
        "claim.relation",
        author_key,
        "2026-10-04T00:00:00Z",
        &fields,
    )
}

/// Section 6 with Section 10.6: a `supersedes` is a revision when its
/// author signed the target or holds an immediate `lineage` delegation
/// from that key, and a proposal otherwise.
#[test]
fn supersedes_is_felicitous_from_the_author_or_a_lineage_delegate() {
    let ka = author("K_a");
    let kb = author("K_b");
    let mut g = Graph::new();
    let (old, old_bytes) = claim(
        &ka,
        "2026-10-01T00:00:00Z",
        "definitional",
        "x: a thing",
        &[],
    );
    add(&mut g, &old, &old_bytes).unwrap();

    let (own_version, own_bytes) = claim(
        &ka,
        "2026-10-02T00:00:00Z",
        "definitional",
        "x: a thing, v2",
        &[],
    );
    add(&mut g, &own_version, &own_bytes).unwrap();
    let (own_rel, own_rel_bytes) = relation(
        &ka,
        "2026-10-02T00:00:00Z",
        "supersedes",
        &own_version,
        &old,
    );
    add(&mut g, &own_rel, &own_rel_bytes).unwrap();
    assert!(
        g.supersedes_is_felicitous(&own_rel),
        "the original author revises"
    );

    let (other_version, other_bytes) = claim(
        &kb,
        "2026-10-03T00:00:00Z",
        "definitional",
        "x: a thing, v3",
        &[],
    );
    add(&mut g, &other_version, &other_bytes).unwrap();
    let (other_rel, other_rel_bytes) = relation(
        &kb,
        "2026-10-03T00:00:00Z",
        "supersedes",
        &other_version,
        &old,
    );
    add(&mut g, &other_rel, &other_rel_bytes).unwrap();
    assert!(
        !g.supersedes_is_felicitous(&other_rel),
        "another key only proposes"
    );

    let (del, del_bytes) = delegation(&ka, &ka, &kb, "lineage", Some("immediate"));
    add(&mut g, &del, &del_bytes).unwrap();
    assert!(
        g.supersedes_is_felicitous(&other_rel),
        "a lineage delegate revises"
    );
    assert!(
        !g.supersedes_is_felicitous(&del),
        "only supersedes relations qualify"
    );
}

#[test]
fn only_an_immediate_lineage_delegation_from_the_delegator_counts() {
    let ka = author("K_a");
    let kb = author("K_b");
    let kc = author("K_c");
    let delegator: Cid = ka.parse().unwrap();
    let delegate: Cid = kb.parse().unwrap();
    let mut g = Graph::new();

    let (other, otherb) = delegation(&ka, &ka, &kb, "stewardship", None);
    add(&mut g, &other, &otherb).unwrap();
    let (dormant, dormantb) = delegation(&ka, &ka, &kb, "lineage", Some("on-dormancy"));
    add(&mut g, &dormant, &dormantb).unwrap();
    let (forged, forgedb) = delegation(&kc, &ka, &kb, "lineage", None);
    add(&mut g, &forged, &forgedb).unwrap();
    assert!(!g.delegates_lineage(&delegator, &delegate));

    let (real, realb) = delegation(&ka, &ka, &kb, "lineage", None);
    add(&mut g, &real, &realb).unwrap();
    assert!(g.delegates_lineage(&delegator, &delegate));

    // Withdrawn by the delegating key, it no longer counts.
    let (note, noteb) = claim(&ka, "2026-10-05T00:00:00Z", "attributive", "withdrawn", &[]);
    add(&mut g, &note, &noteb).unwrap();
    let (ret, retb) = relation(&ka, "2026-10-05T00:00:00Z", "retracts", &note, &real);
    add(&mut g, &ret, &retb).unwrap();
    assert!(!g.delegates_lineage(&delegator, &delegate));
}

/// Section 6 with Section 10.6: a delegate's successor is part of the
/// authoritative lineage, and so is its head.
#[test]
fn a_lineage_delegate_extends_the_authoritative_lineage() {
    let ka = author("K_a");
    let kb = author("K_b");
    let mut g = Graph::new();
    let (original, original_bytes) = claim(
        &ka,
        "2026-10-01T00:00:00Z",
        "definitional",
        "y: a thing",
        &[],
    );
    add(&mut g, &original, &original_bytes).unwrap();
    let (next, next_bytes) = claim(
        &kb,
        "2026-10-02T00:00:00Z",
        "definitional",
        "y: a thing, v2",
        &[],
    );
    add(&mut g, &next, &next_bytes).unwrap();
    let (edge, edge_bytes) = relation(&kb, "2026-10-02T00:00:00Z", "supersedes", &next, &original);
    add(&mut g, &edge, &edge_bytes).unwrap();
    assert_eq!(
        g.lineage(&original, Lineage::Authoritative).heads,
        vec![original.clone()]
    );

    let (del, del_bytes) = delegation(&ka, &ka, &kb, "lineage", None);
    add(&mut g, &del, &del_bytes).unwrap();
    assert_eq!(
        g.lineage(&original, Lineage::Authoritative).heads,
        vec![next]
    );
}

/// A key object for `seed`, rotating from `rotates` if given, with its
/// identifier and public key.
fn key(seed: u8, rotates: Option<&Cid>) -> (Cid, Vec<u8>, [u8; 32]) {
    let secret = [seed; 32];
    let public = publet_core::verifying_key(publet_core::SigAlg::Ed25519, &secret).unwrap();
    let mut fields = vec![
        ("alg", Value::Text("ed25519".into())),
        ("pubkey", Value::Bytes(public.clone())),
        ("principal", Value::Text("human".into())),
        ("label", Value::Text("a release key".into())),
    ];
    if let Some(previous) = rotates {
        fields.push(("rotates", Value::Text(previous.to_string())));
    }
    let self_author = Cid::of(&public, HashAlg::Sha2_256).to_string();
    let (cid, bytes) = build("key", &self_author, "2026-10-12T00:00:00Z", &fields);
    (cid, bytes, secret)
}

/// A `sig` object by `key` (with `secret`) over `target`'s bytes.
fn sig(
    key: &Cid,
    secret: &[u8; 32],
    purpose: &str,
    target: &Cid,
    target_bytes: &[u8],
) -> (Cid, Vec<u8>) {
    let value = publet_core::sign_legacy_ed25519(secret, purpose, target_bytes).unwrap();
    build(
        "sig",
        &key.to_string(),
        "2026-10-12T00:00:00Z",
        &[
            ("target", Value::Text(target.to_string())),
            ("alg", Value::Text("ed25519".into())),
            ("value", Value::Bytes(value)),
            ("purpose", Value::Text(purpose.into())),
        ],
    )
}

/// Section 10.5: a new key object with `rotates` set, signed by both keys
/// for the rotation purpose, transfers continuity, so the new key's
/// `supersedes` of the old key's object is a revision. A rotation signed by
/// one key only, or for another purpose, transfers nothing.
// covers: Graph::rotated_from, Graph::continues_key, Graph::supersedes_is_felicitous
#[test]
fn a_rotation_signed_by_both_keys_continues_the_old_key() {
    let (old_key, old_bytes, old_secret) = key(1, None);
    let (new_key, new_bytes, new_secret) = key(2, Some(&old_key));
    let mut g = Graph::new();
    add(&mut g, &old_key, &old_bytes).unwrap();
    add(&mut g, &new_key, &new_bytes).unwrap();

    let (v1, v1_bytes) = claim(
        &old_key.to_string(),
        "2026-10-01T00:00:00Z",
        "definitional",
        "x",
        &[],
    );
    add(&mut g, &v1, &v1_bytes).unwrap();
    let (v2, v2_bytes) = claim(
        &new_key.to_string(),
        "2026-10-13T00:00:00Z",
        "definitional",
        "x, v2",
        &[],
    );
    add(&mut g, &v2, &v2_bytes).unwrap();
    let (rel, rel_bytes) = relation(
        &new_key.to_string(),
        "2026-10-13T00:00:00Z",
        "supersedes",
        &v2,
        &v1,
    );
    add(&mut g, &rel, &rel_bytes).unwrap();

    assert_eq!(g.rotated_from(&new_key), None, "no signatures yet");
    assert!(
        !g.supersedes_is_felicitous(&rel),
        "an unsigned rotation proposes"
    );

    // Signed by the new key only: not both keys.
    let (s_new, s_new_bytes) = sig(&new_key, &new_secret, "rotation", &new_key, &new_bytes);
    add(&mut g, &s_new, &s_new_bytes).unwrap();
    assert_eq!(
        g.rotated_from(&new_key),
        None,
        "one signature is not consent"
    );

    // The old key signing for another purpose does not count either.
    let (s_other, s_other_bytes) = sig(&old_key, &old_secret, "authored", &new_key, &new_bytes);
    add(&mut g, &s_other, &s_other_bytes).unwrap();
    assert_eq!(
        g.rotated_from(&new_key),
        None,
        "a signature for another purpose"
    );

    let (s_old, s_old_bytes) = sig(&old_key, &old_secret, "rotation", &new_key, &new_bytes);
    add(&mut g, &s_old, &s_old_bytes).unwrap();
    assert_eq!(g.rotated_from(&new_key), Some(old_key.clone()));
    assert!(g.continues_key(&old_key, &new_key));
    assert!(
        !g.continues_key(&new_key, &old_key),
        "continuity runs forward only"
    );
    assert!(g.supersedes_is_felicitous(&rel), "the rotated key revises");
    assert_eq!(
        g.lineage(&v1, Lineage::Authoritative).heads,
        vec![v2.clone()],
        "the new key's version heads the authoritative lineage"
    );
}

/// A chain of rotations is followed, and a signature that does not verify
/// is not counted.
// covers: Graph::continues_key, Graph::rotated_from
#[test]
fn rotations_chain_and_forged_signatures_do_not_count() {
    let (k1, b1, s1) = key(1, None);
    let (k2, b2, s2) = key(2, Some(&k1));
    let (k3, b3, s3) = key(3, Some(&k2));
    let mut g = Graph::new();
    for (c, b) in [(&k1, &b1), (&k2, &b2), (&k3, &b3)] {
        add(&mut g, c, b).unwrap();
    }
    for (signer, secret, target, bytes) in [
        (&k1, &s1, &k2, &b2),
        (&k2, &s2, &k2, &b2),
        (&k2, &s2, &k3, &b3),
        (&k3, &s3, &k3, &b3),
    ] {
        let (c, b) = sig(signer, secret, "rotation", target, bytes);
        add(&mut g, &c, &b).unwrap();
    }
    assert!(g.continues_key(&k1, &k3), "two rotations");

    // A key claiming to rotate from k1, with a signature by k1's identifier
    // made with another secret, does not continue k1.
    let (k4, b4, s4) = key(4, Some(&k1));
    add(&mut g, &k4, &b4).unwrap();
    let (c, b) = sig(&k4, &s4, "rotation", &k4, &b4);
    add(&mut g, &c, &b).unwrap();
    let (c, b) = sig(&k1, &[9; 32], "rotation", &k4, &b4);
    add(&mut g, &c, &b).unwrap();
    assert_eq!(g.rotated_from(&k4), None, "a forged signature");
    assert!(!g.continues_key(&k1, &k4));
}

/// Section 5.2: a load reports an inadmissible object and goes on, where
/// `insert` and `validate`, which authoring uses, refuse it.
#[test]
fn a_load_leaves_out_what_authoring_refuses() {
    let ka = author("K_a");
    let (p, pb) = claim(
        &ka,
        "2026-09-12T10:00:00Z",
        "definitional",
        "term: a meaning",
        &[],
    );
    let (v, vb) = verdict(&ka, &p, None);

    let graph =
        publet_graph::load::from_objects(vec![(p.clone(), pb.clone()), (v.clone(), vb.clone())])
            .unwrap();
    assert!(graph.object(&p).is_some(), "the rest loads");
    assert!(graph.object(&v).is_none(), "the verdict is left out");
    let left_out: Vec<&Cid> = graph.dropped().iter().map(|d| &d.cid).collect();
    assert_eq!(left_out, vec![&v]);

    let mut strict = Graph::new();
    add(&mut strict, &p, &pb).unwrap();
    assert!(
        add(&mut strict, &v, &vb).is_err(),
        "insert still refuses it"
    );
}

/// Section 15: a reader that trusts no attester counts a legacy signature
/// until 2027-03-31 and not after. A reader that trusts one goes by what
/// its attestations cover, whatever the date: the date alone never makes
/// a legacy signature count.
// covers: Graph::set_legacy_cutoff_passed, Graph::set_attested, Graph::signature_status, after_legacy_cutoff
#[test]
fn the_legacy_cutoff_applies_only_to_a_reader_with_no_attester() {
    use publet_graph::{LEGACY_CUTOFF, SignatureStatus, after_legacy_cutoff};
    assert_eq!(LEGACY_CUTOFF, "2027-03-31");
    assert!(!after_legacy_cutoff("2027-03-31"));
    assert!(!after_legacy_cutoff("2026-12-18T15:00:00Z"));
    assert!(after_legacy_cutoff("2027-04-01"));
    assert!(after_legacy_cutoff("2027-04-01T00:00:00Z"));
    assert!(after_legacy_cutoff("not a date"));

    let (key_cid, key_bytes, secret) = key(1, None);
    let (claim_cid, claim_bytes) = claim(
        &key_cid.to_string(),
        "2026-10-12T00:00:00Z",
        "definitional",
        "a legacy claim",
        &[],
    );
    let (sig_cid, sig_bytes) = sig(&key_cid, &secret, "authored", &claim_cid, &claim_bytes);
    let mut g = Graph::new();
    add(&mut g, &key_cid, &key_bytes).unwrap();
    add(&mut g, &claim_cid, &claim_bytes).unwrap();
    add(&mut g, &sig_cid, &sig_bytes).unwrap();

    // No attester: the date decides.
    assert_eq!(g.signature_status(&claim_cid), SignatureStatus::Legacy);
    g.set_legacy_cutoff_passed(true);
    assert_eq!(g.signature_status(&claim_cid), SignatureStatus::Unattested);

    // An attester: coverage decides, before the cutoff and after it.
    g.set_attested(Some(publet_graph::attest::Attested::default()));
    for passed in [false, true] {
        g.set_legacy_cutoff_passed(passed);
        assert_eq!(g.signature_status(&claim_cid), SignatureStatus::Unattested);
    }
}

/// A `key-link` object by `to`, linking it to `from` (Section 10.5).
fn key_link(from: &Cid, to: &Cid) -> (Cid, Vec<u8>) {
    build(
        publet_graph::KEY_LINK,
        &to.to_string(),
        "2026-10-13T00:00:00Z",
        &[
            ("from", Value::Text(from.to_string())),
            ("to", Value::Text(to.to_string())),
        ],
    )
}

/// Section 10.5: a key made without `rotates` continues the key a link
/// names, once both keys signed the link for the rotation purpose -- and
/// not with either signature missing.
// covers: Graph::rotated_from, Graph::continues_key
#[test]
fn a_link_signed_by_both_keys_continues_the_old_key() {
    let (old_key, old_bytes, old_secret) = key(1, None);
    let (new_key, new_bytes, new_secret) = key(2, None);
    let (link, link_bytes) = key_link(&old_key, &new_key);
    let (by_old, by_old_bytes) = sig(&old_key, &old_secret, "rotation", &link, &link_bytes);
    let (by_new, by_new_bytes) = sig(&new_key, &new_secret, "rotation", &link, &link_bytes);
    let base = [
        (&old_key, &old_bytes),
        (&new_key, &new_bytes),
        (&link, &link_bytes),
    ];

    let mut g = Graph::new();
    for (c, b) in base {
        add(&mut g, c, b).unwrap();
    }
    assert_eq!(g.rotated_from(&new_key), None, "no signature");
    add(&mut g, &by_old, &by_old_bytes).unwrap();
    assert_eq!(g.rotated_from(&new_key), None, "the old key's alone");

    let mut g = Graph::new();
    for (c, b) in base {
        add(&mut g, c, b).unwrap();
    }
    add(&mut g, &by_new, &by_new_bytes).unwrap();
    assert_eq!(g.rotated_from(&new_key), None, "the new key's alone");
    add(&mut g, &by_old, &by_old_bytes).unwrap();
    assert_eq!(g.rotated_from(&new_key), Some(old_key.clone()));
    assert!(g.continues_key(&old_key, &new_key));
    assert!(
        !g.continues_key(&new_key, &old_key),
        "continuity runs forward only"
    );

    // A link signed for another purpose links nothing.
    let mut g = Graph::new();
    for (c, b) in base {
        add(&mut g, c, b).unwrap();
    }
    for (signer, secret) in [(&old_key, &old_secret), (&new_key, &new_secret)] {
        let (c, b) = sig(signer, secret, "authored", &link, &link_bytes);
        add(&mut g, &c, &b).unwrap();
    }
    assert_eq!(g.rotated_from(&new_key), None, "signed for another purpose");
}

/// A key continues at most one earlier key: two signed links naming
/// different earlier keys leave it continuing neither, whichever loads
/// first, and a key object with `rotates` reads no link.
// covers: Graph::rotated_from
#[test]
fn two_links_or_a_link_beside_rotates_do_not_count() {
    let (first, first_bytes, first_secret) = key(1, None);
    let (second, second_bytes, second_secret) = key(3, None);
    let (new_key, new_bytes, new_secret) = key(2, None);
    let signed_link = |from: &Cid, from_secret: &[u8; 32]| {
        let (link, link_bytes) = key_link(from, &new_key);
        let by_from = sig(from, from_secret, "rotation", &link, &link_bytes);
        let by_new = sig(&new_key, &new_secret, "rotation", &link, &link_bytes);
        vec![(link, link_bytes), by_from, by_new]
    };
    let one = signed_link(&first, &first_secret);
    let other = signed_link(&second, &second_secret);
    let keys = [
        (first.clone(), first_bytes.clone()),
        (second.clone(), second_bytes.clone()),
        (new_key.clone(), new_bytes.clone()),
    ];
    for order in [[&one, &other], [&other, &one]] {
        let mut g = Graph::new();
        for (c, b) in keys.iter().chain(order[0].iter()).chain(order[1].iter()) {
            add(&mut g, c, b).unwrap();
        }
        assert_eq!(g.rotated_from(&new_key), None, "two earlier keys");
        assert!(!g.continues_key(&first, &new_key));
        assert!(!g.continues_key(&second, &new_key));
    }
    // One link alone, in either order with the keys, counts.
    let mut g = Graph::new();
    for (c, b) in one.iter().rev().chain(keys.iter()) {
        add(&mut g, c, b).unwrap();
    }
    assert_eq!(g.rotated_from(&new_key), Some(first.clone()));

    // A key object that rotates from `first` reads no link to `second`.
    let (rotating, rotating_bytes, rotating_secret) = key(4, Some(&first));
    let (link, link_bytes) = key_link(&second, &rotating);
    let mut g = Graph::new();
    for (c, b) in [
        (first.clone(), first_bytes.clone()),
        (second.clone(), second_bytes.clone()),
        (rotating.clone(), rotating_bytes.clone()),
        (link.clone(), link_bytes.clone()),
        sig(&second, &second_secret, "rotation", &link, &link_bytes),
        sig(&rotating, &rotating_secret, "rotation", &link, &link_bytes),
        sig(
            &first,
            &first_secret,
            "rotation",
            &rotating,
            &rotating_bytes,
        ),
        sig(
            &rotating,
            &rotating_secret,
            "rotation",
            &rotating,
            &rotating_bytes,
        ),
    ] {
        add(&mut g, &c, &b).unwrap();
    }
    assert_eq!(g.rotated_from(&rotating), Some(first.clone()));
    assert!(!g.continues_key(&second, &rotating));
}
