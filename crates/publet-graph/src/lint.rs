//! Section 5.7 over a loaded graph.
//!
//! The tests themselves live in `publet-lint`, which sees one claim's text
//! and nothing else. This module answers the one question that needs the
//! graph -- which terms are contested -- and hands the answer down.

use publet_core::Cid;
use publet_lint::Term;

use crate::graph::Graph;
use crate::view::{Class, ProseClaim, RelationKind};

pub use publet_lint::Finding;

/// Run the structural tests over a claim's content alone.
///
/// Use [`check_in`] where a graph is available: it additionally reports
/// contested terms the claim uses without declaring.
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_graph::{Graph, check};
///
/// /// Insert an object of `kind` with these body fields.
/// fn insert(graph: &mut Graph, kind: &str, fields: Vec<(&str, Value)>) -> Result<Cid, Box<dyn std::error::Error>> {
///     let author = Cid::of(b"an author's key", HashAlg::DEFAULT).to_string();
///     let mut builder = Object::builder(kind, &author).created("2026-09-12T10:00:00Z");
///     for (key, value) in fields {
///         builder = builder.field(key, value);
///     }
///     let bytes = builder.build()?;
///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
///     Ok(cid)
/// }
/// let text = |s: &str| Value::Text(s.to_owned());
/// let prose = |class: &str, content: &str, depends: &[&Cid]| {
///     vec![
///         ("class", text(class)),
///         ("lang", text("en")),
///         ("content", text(content)),
///         ("depends", Value::Array(depends.iter().map(|c| text(&c.to_string())).collect())),
///     ]
/// };
///
/// let mut graph = Graph::new();
/// let two = insert(&mut graph, "claim.prose", prose("normative", "Fund the trial and publish the protocol.", &[]))?;
/// let one = insert(&mut graph, "claim.prose", prose("normative", "Publish the protocol before enrolment.", &[]))?;
///
/// let findings = check(graph.prose_claim(&two).expect("held"));
/// assert_eq!(findings.first().map(|f| f.test), Some("single-assertion"));
/// assert!(check(graph.prose_claim(&one).expect("held")).is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn check(claim: &ProseClaim) -> Vec<Finding> {
    publet_lint::check(claim.content(), &[], claim.class().content_is_assertion())
}

/// Run the structural tests with the graph's view of which terms are
/// contested.
///
/// A term is contested when a `disputes` relation targets a definitional
/// claim defining it. A claim using such a term must name that definition
/// in its `depends`.
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_graph::{Graph, check, check_in};
///
/// /// Insert an object of `kind` with these body fields.
/// fn insert(graph: &mut Graph, kind: &str, fields: Vec<(&str, Value)>) -> Result<Cid, Box<dyn std::error::Error>> {
///     let author = Cid::of(b"an author's key", HashAlg::DEFAULT).to_string();
///     let mut builder = Object::builder(kind, &author).created("2026-09-12T10:00:00Z");
///     for (key, value) in fields {
///         builder = builder.field(key, value);
///     }
///     let bytes = builder.build()?;
///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
///     Ok(cid)
/// }
/// let text = |s: &str| Value::Text(s.to_owned());
/// let prose = |class: &str, content: &str, depends: &[&Cid]| {
///     vec![
///         ("class", text(class)),
///         ("lang", text("en")),
///         ("content", text(content)),
///         ("depends", Value::Array(depends.iter().map(|c| text(&c.to_string())).collect())),
///     ]
/// };
///
/// let mut graph = Graph::new();
/// let theory = insert(&mut graph, "claim.prose", prose("definitional", "theory: a tested explanation", &[]))?;
/// let rival = insert(&mut graph, "claim.prose", prose("definitional", "theory: a conjecture", &[]))?;
/// insert(&mut graph, "claim.relation", vec![
///     ("kind", text("disputes")),
///     ("from", text(&rival.to_string())),
///     ("to", text(&theory.to_string())),
/// ])?;
/// let silent = insert(&mut graph, "claim.prose", prose("normative", "Teach evolution as a theory.", &[]))?;
/// let declared = insert(&mut graph, "claim.prose", prose("normative", "Teach evolution as a theory.", &[&theory]))?;
///
/// let silent = graph.prose_claim(&silent).expect("held");
/// let found = check_in(&graph, silent);
/// assert_eq!(found.first().map(|f| f.test), Some("undeclared-term"));
/// // Without the graph, nothing says the term is contested.
/// assert!(check(silent).is_empty());
/// assert!(check_in(&graph, graph.prose_claim(&declared).expect("held")).is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn check_in(graph: &Graph, claim: &ProseClaim) -> Vec<Finding> {
    let contested = contested_terms(graph);
    let declared = claim.depends();
    // A definition states its term; it does not use it. Asking a rival
    // definition to declare a dependency on the definition it disputes
    // would make the two circular, and R5 forbids that for good reason.
    let own = graph
        .object(claim.cid())
        .map(|object| claim.terms(object))
        .unwrap_or_default();
    let terms: Vec<Term<'_>> = contested
        .iter()
        .filter(|(word, _)| !own.contains(word))
        .map(|(word, defining)| Term {
            word,
            declared: declared.contains(defining),
        })
        .collect();
    publet_lint::check(
        claim.content(),
        &terms,
        claim.class().content_is_assertion(),
    )
}

/// Terms whose defining claim something disputes, paired with that claim.
///
/// A term nobody disputes needs no declaration: the reader and the author
/// already agree about it, and requiring `depends` on every word would make
/// the list useless. The list exists to pin down the words that are the
/// disagreement.
fn contested_terms(graph: &Graph) -> Vec<(String, Cid)> {
    let mut out = Vec::new();
    for raw in graph.cids() {
        let Ok(cid) = raw.parse::<Cid>() else {
            continue;
        };
        let Some(claim) = graph.prose_claim(&cid) else {
            continue;
        };
        if claim.class() != Class::Definitional {
            continue;
        }
        if graph.incoming(RelationKind::Disputes, &cid).is_empty() {
            continue;
        }
        let Some(object) = graph.object(&cid) else {
            continue;
        };
        for term in claim.terms(object) {
            out.push((term, cid.clone()));
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}
