//! Definitional divergence and staleness (Section 9.2).
//!
//! A large share of apparent factual disagreement is definitional
//! disagreement conducted in the vocabulary of fact. Because `depends` is
//! explicit, it is computable rather than a matter of noticing.
//!
//! The two outcomes have different remedies, which is why they are reported
//! separately rather than as one "the parties disagree about a word":
//!
//! - **Divergence** — the definitions have no common genesis. The parties
//!   mean different things. The response is two scoped claims, one under
//!   each definition.
//! - **Staleness** — the definitions are different generations of one
//!   lineage. The parties mean the same thing, one of them as it was
//!   understood earlier. The response is to supersede against the head, or
//!   to say in `scope` why the earlier generation is intended.

use std::collections::BTreeMap;

use publet_core::Cid;

use crate::GraphError;
use crate::graph::{Graph, Lineage};
use crate::view::Class;

/// One term two claims presuppose differently.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermConflict {
    /// The term both definitions define.
    pub term: String,
    /// The definitional claim the first party depends on.
    pub left: Cid,
    /// The definitional claim the second party depends on.
    pub right: Cid,
}

/// The result of comparing two claims' definitional premises.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Divergence {
    /// Terms whose definitions have no common genesis.
    pub divergent: Vec<TermConflict>,
    /// Terms whose definitions are generations of one lineage.
    pub stale: Vec<TermConflict>,
}

impl Divergence {
    /// Whether anything was found.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Graph, compare};
    ///
    /// /// Insert a prose claim of `class` saying `content`, presupposing `depends`.
    /// fn claim(graph: &mut Graph, class: &str, content: &str, depends: &[&Cid]) -> Result<Cid, Box<dyn std::error::Error>> {
    ///     let author = Cid::of(b"an author's key", HashAlg::DEFAULT).to_string();
    ///     let bytes = Object::builder("claim.prose", &author)
    ///         .created("2026-09-12T10:00:00Z")
    ///         .field("class", Value::Text(class.into()))
    ///         .field("lang", Value::Text("en".into()))
    ///         .field("content", Value::Text(content.into()))
    ///         .field("depends", Value::Array(depends.iter().map(|c| Value::Text(c.to_string())).collect()))
    ///         .build()?;
    ///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
    ///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
    ///     Ok(cid)
    /// }
    ///
    /// let mut graph = Graph::new();
    /// let theory = claim(&mut graph, "definitional", "theory: a tested explanation", &[])?;
    /// let a = claim(&mut graph, "normative", "Teach evolution as a theory.", &[&theory])?;
    /// let b = claim(&mut graph, "normative", "Call it a theory in class.", &[&theory])?;
    ///
    /// // Both presuppose the same definition: nothing to report.
    /// assert!(compare(&graph, &a, &b, &|_| false)?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.divergent.is_empty() && self.stale.is_empty()
    }
}

/// Compare the definitional premises of two claims.
///
/// `trusted` decides whose `equivalent` relations count, since a trusted
/// equivalence between two definitions means the parties do not in fact
/// disagree. Whose assertions count is a viewpoint question, so the
/// predicate is supplied by the caller.
///
/// # Errors
///
/// Returns [`GraphError`] if either dependency closure contains a cycle.
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_graph::{Graph, compare};
///
/// /// Insert a prose claim of `class` saying `content`, presupposing `depends`.
/// fn claim(graph: &mut Graph, class: &str, content: &str, depends: &[&Cid]) -> Result<Cid, Box<dyn std::error::Error>> {
///     let author = Cid::of(b"an author's key", HashAlg::DEFAULT).to_string();
///     let bytes = Object::builder("claim.prose", &author)
///         .created("2026-09-12T10:00:00Z")
///         .field("class", Value::Text(class.into()))
///         .field("lang", Value::Text("en".into()))
///         .field("content", Value::Text(content.into()))
///         .field("depends", Value::Array(depends.iter().map(|c| Value::Text(c.to_string())).collect()))
///         .build()?;
///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
///     Ok(cid)
/// }
///
/// let mut graph = Graph::new();
/// // Two definitions of one word, with no common genesis.
/// let science = claim(&mut graph, "definitional", "theory (science): a tested explanation", &[])?;
/// let speech = claim(&mut graph, "definitional", "theory (ordinary speech): a conjecture", &[])?;
/// let left = claim(&mut graph, "normative", "Teach evolution as a theory.", &[&science])?;
/// let right = claim(&mut graph, "normative", "Evolution is only a theory.", &[&speech])?;
///
/// let found = compare(&graph, &left, &right, &|_| false)?;
/// assert_eq!(found.divergent.len(), 1);
/// assert_eq!(found.divergent[0].term, "theory");
/// assert_eq!((&found.divergent[0].left, &found.divergent[0].right), (&science, &speech));
/// assert!(found.stale.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn compare(
    graph: &Graph,
    left: &Cid,
    right: &Cid,
    trusted: &dyn Fn(&Cid) -> bool,
) -> Result<Divergence, GraphError> {
    let left_terms = definitional_terms(graph, left)?;
    let right_terms = definitional_terms(graph, right)?;

    let mut out = Divergence::default();
    for (term, left_def) in &left_terms {
        let Some(right_def) = right_terms.get(term) else {
            continue;
        };
        if left_def == right_def {
            continue;
        }
        // A trusted equivalence means the parties are not disagreeing.
        if graph
            .equivalence_class(left_def, trusted)
            .iter()
            .any(|c| c == right_def)
        {
            continue;
        }
        let conflict = TermConflict {
            term: term.clone(),
            left: left_def.clone(),
            right: right_def.clone(),
        };
        // Genesis identity is what separates the two outcomes: one lineage
        // means one concept seen at two moments; two lineages mean two
        // concepts sharing a word.
        let left_genesis = graph.lineage(left_def, Lineage::Authoritative).genesis;
        let right_genesis = graph.lineage(right_def, Lineage::Authoritative).genesis;
        if left_genesis == right_genesis {
            out.stale.push(conflict);
        } else {
            out.divergent.push(conflict);
        }
    }
    Ok(out)
}

/// Terms defined by the definitional claims in a claim's closure.
/// How a set of claims divides on one term.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermPartition {
    /// The term they divide on.
    pub term: String,
    /// One entry per definition in play: the definition, and the claims
    /// presupposing it. Ordered largest group first, so the minority
    /// readings -- the ones worth looking at -- sort to the end.
    pub groups: Vec<(Cid, Vec<Cid>)>,
}

/// Partition claims by which definition of each shared term they use.
///
/// `compare` answers whether two claims differ. That is not the question a
/// corpus drawn from several sources asks: with four sources and one term,
/// what is wanted is how all four divide and which one stands alone.
/// Pairwise comparison answers it in six runs and no aggregate.
///
/// Only terms with more than one definition in play are returned. Agreement
/// is the ordinary case and reporting it would bury the disagreements.
///
/// # Errors
///
/// Returns [`GraphError`] if a dependency closure cannot be resolved.
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_graph::{Graph, partition};
///
/// /// Insert a prose claim of `class` saying `content`, presupposing `depends`.
/// fn claim(graph: &mut Graph, class: &str, content: &str, depends: &[&Cid]) -> Result<Cid, Box<dyn std::error::Error>> {
///     let author = Cid::of(b"an author's key", HashAlg::DEFAULT).to_string();
///     let bytes = Object::builder("claim.prose", &author)
///         .created("2026-09-12T10:00:00Z")
///         .field("class", Value::Text(class.into()))
///         .field("lang", Value::Text("en".into()))
///         .field("content", Value::Text(content.into()))
///         .field("depends", Value::Array(depends.iter().map(|c| Value::Text(c.to_string())).collect()))
///         .build()?;
///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
///     Ok(cid)
/// }
///
/// let mut graph = Graph::new();
/// let science = claim(&mut graph, "definitional", "theory (science): a tested explanation", &[])?;
/// let speech = claim(&mut graph, "definitional", "theory (ordinary speech): a conjecture", &[])?;
/// let a = claim(&mut graph, "normative", "Teach evolution as a theory.", &[&science])?;
/// let b = claim(&mut graph, "normative", "Call it a theory in class.", &[&science])?;
/// let c = claim(&mut graph, "normative", "Evolution is only a theory.", &[&speech])?;
///
/// let split = partition(&graph, &[a, b, c.clone()])?;
/// assert_eq!(split.len(), 1);
/// assert_eq!(split[0].term, "theory");
/// // The largest group first; the claim standing alone last.
/// assert_eq!(split[0].groups[0].0, science);
/// assert_eq!(split[0].groups[0].1.len(), 2);
/// assert_eq!(split[0].groups[1], (speech, vec![c]));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn partition(graph: &Graph, prose_claims: &[Cid]) -> Result<Vec<TermPartition>, GraphError> {
    // term -> definition -> the claims presupposing that definition
    let mut seen: BTreeMap<String, BTreeMap<String, Vec<Cid>>> = BTreeMap::new();
    for cid in prose_claims {
        for (term, definition) in definitional_terms(graph, cid)? {
            seen.entry(term)
                .or_default()
                .entry(definition.to_string())
                .or_default()
                .push(cid.clone());
        }
    }

    let mut out = Vec::new();
    for (term, by_definition) in seen {
        if by_definition.len() < 2 {
            continue;
        }
        let mut groups: Vec<(Cid, Vec<Cid>)> = by_definition
            .into_iter()
            .filter_map(|(definition, mut members)| {
                members.sort_by_key(ToString::to_string);
                definition.parse::<Cid>().ok().map(|d| (d, members))
            })
            .collect();
        // Largest first, then by identifier so the order is stable.
        groups.sort_by(|a, b| {
            b.1.len()
                .cmp(&a.1.len())
                .then_with(|| a.0.to_string().cmp(&b.0.to_string()))
        });
        out.push(TermPartition { term, groups });
    }
    Ok(out)
}

fn definitional_terms(graph: &Graph, cid: &Cid) -> Result<BTreeMap<String, Cid>, GraphError> {
    let mut out = BTreeMap::new();
    for dep in graph.depends_closure(cid)? {
        let Some(claim) = graph.prose_claim(&dep) else {
            continue;
        };
        if claim.class() != Class::Definitional {
            continue;
        }
        let Some(object) = graph.object(&dep) else {
            continue;
        };
        for term in claim.terms(object) {
            out.insert(term, dep.clone());
        }
    }
    Ok(out)
}
