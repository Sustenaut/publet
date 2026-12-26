//! Domain manifests and their constraints (Section 14.1).
//!
//! Three constraints make local-first operation achievable, and they are
//! normative because without them the property fails silently rather than
//! loudly: a domain is closed under `depends`, contains no blobs, and
//! respects a declared size bound.

use publet_core::{Cid, Object, cbor::Value};
use thiserror::Error;

/// A domain manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// Human-readable label. Advisory only.
    pub label: String,
    /// The membership snapshot this manifest names.
    pub snapshot: Cid,
    /// Declared byte ceiling.
    pub bound: u64,
    /// Actual size in bytes.
    pub size: u64,
    /// Relations the domain is closed under.
    pub closed_under: Vec<String>,
    /// The predecessor, when this manifest was produced by a split.
    pub split_of: Option<Cid>,
}

/// Why a manifest is invalid.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum ManifestError {
    /// A required field was absent.
    #[error("manifest is missing `{field}`")]
    MissingField {
        /// The absent field.
        field: &'static str,
    },
    /// A field had the wrong type.
    #[error("manifest field `{field}` must be {expected}")]
    BadField {
        /// The offending field.
        field: &'static str,
        /// What is required.
        expected: &'static str,
    },
    /// The domain exceeds the bound it declared.
    #[error(
        "domain is {size} bytes against a declared bound of {bound}; \
         it must be split, or local-first retrieval stops being affordable"
    )]
    OverBound {
        /// Actual size.
        size: u64,
        /// Declared ceiling.
        bound: u64,
    },
    /// The domain is not closed under `depends`.
    #[error(
        "domain is not closed under `depends`: {cid} is required by a member \
         and absent; evaluating a replica would need a fetch, and the privacy \
         property is lost on the first unresolved term"
    )]
    NotClosed {
        /// The missing dependency.
        cid: String,
    },
}

impl Manifest {
    /// Read a manifest from a verified object.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_domain::{Manifest, ManifestError};
    ///
    /// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256).to_string();
    /// let manifest = |size: u64| {
    ///     Object::builder("domain", &name("the publisher's key"))
    ///         .created("2026-10-05T00:00:00Z")
    ///         .field("label", Value::Text("tides".into()))
    ///         .field("snapshot", Value::Text(name("the root")))
    ///         .field("bound", Value::Uint(1_000))
    ///         .field("size", Value::Uint(size))
    ///         .build()
    /// };
    /// let bytes = manifest(600)?;
    /// assert_eq!(Manifest::from_object(Object::parse(&bytes)?.peek())?.label, "tides");
    ///
    /// let bytes = manifest(2_000)?;
    /// let refused = Manifest::from_object(Object::parse(&bytes)?.peek());
    /// assert_eq!(refused, Err(ManifestError::OverBound { size: 2_000, bound: 1_000 }));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ManifestError`] if `snapshot`, `bound` or `size` is absent or
    /// ill-typed, or if the declared size exceeds the declared bound. The other
    /// fields claim less when they cannot be read: the label is then empty, no
    /// closure is claimed, and no split is named.
    pub fn from_object(object: &Object) -> Result<Self, ManifestError> {
        let body = object.body();
        let uint = |field: &'static str| -> Result<u64, ManifestError> {
            body.get(field)
                .and_then(Value::as_uint)
                .ok_or(ManifestError::MissingField { field })
        };
        let manifest = Self {
            label: body
                .get("label")
                .and_then(Value::as_text)
                .unwrap_or_default()
                .to_owned(),
            snapshot: body
                .get("snapshot")
                .and_then(Value::as_text)
                .and_then(|t| t.parse().ok())
                .ok_or(ManifestError::BadField {
                    field: "snapshot",
                    expected: "a CID string",
                })?,
            bound: uint("bound")?,
            size: uint("size")?,
            closed_under: match body.get("closed_under") {
                Some(Value::Array(items)) => items
                    .iter()
                    .filter_map(|v| v.as_text().map(ToOwned::to_owned))
                    .collect(),
                _ => Vec::new(),
            },
            split_of: body
                .get("split_of")
                .and_then(Value::as_text)
                .and_then(|t| t.parse().ok()),
        };
        if manifest.size > manifest.bound {
            return Err(ManifestError::OverBound {
                size: manifest.size,
                bound: manifest.bound,
            });
        }
        Ok(manifest)
    }

    /// Whether the manifest claims closure under `depends`.
    ///
    /// # Examples
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_domain::Manifest;
    ///
    /// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("domain", &name("the publisher's key"))
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("snapshot", Value::Text(name("the root")))
    ///     .field("bound", Value::Uint(1_000))
    ///     .field("size", Value::Uint(600))
    ///     .field("closed_under", Value::Array(vec![Value::Text("depends".into())]))
    ///     .build()?;
    /// assert!(Manifest::from_object(Object::parse(&bytes)?.peek())?.claims_depends_closure());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn claims_depends_closure(&self) -> bool {
        self.closed_under.iter().any(|r| r == "depends")
    }
}

/// Check that every member's `depends` closure is inside the domain.
///
/// A member that is no identifier, that `graph` does not hold, or whose
/// `depends` form a cycle is passed over: what it depends on cannot be said.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_domain::{ManifestError, check_depends_closure};
/// use publet_graph::Graph;
///
/// // Adds an object by one author to `graph`, and returns its identifier.
/// fn add(graph: &mut Graph, kind: &str, fields: &[(&str, Value)]) -> Result<Cid, Box<dyn std::error::Error>> {
///     let author = Cid::of(b"the author's key object", HashAlg::DEFAULT).to_string();
///     let mut builder = Object::builder(kind, &author).created("2026-10-05T00:00:00Z");
///     for (name, value) in fields {
///         builder = builder.field(name, value.clone());
///     }
///     let bytes = builder.build()?;
///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
///     Ok(cid)
/// }
/// let text = |text: &str| Value::Text(text.to_owned());
///
/// let mut graph = Graph::new();
/// let tide = add(&mut graph, "claim.prose", &[
///     ("class", text("definitional")),
///     ("lang", text("en")),
///     ("content", text("tide: the rise and fall of the sea")),
/// ])?;
/// let spring = add(&mut graph, "claim.prose", &[
///     ("class", text("definitional")),
///     ("lang", text("en")),
///     ("content", text("spring tide: a tide that is higher than the others")),
///     ("depends", Value::Array(vec![text(&tide.to_string())])),
/// ])?;
///
/// check_depends_closure(&graph, &[spring.to_string(), tide.to_string()])?;
///
/// // Without the definition, a reader of the domain would have to fetch it.
/// let open = check_depends_closure(&graph, &[spring.to_string()]);
/// assert_eq!(open, Err(ManifestError::NotClosed { cid: tide.to_string() }));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Complexity
///
/// One [`depends_closure`](publet_graph::Graph::depends_closure) for each
/// member, so a domain whose members depend on each other in a long chain costs
/// the square of its length.
///
/// # Errors
///
/// Returns [`ManifestError::NotClosed`] naming the first absent dependency
/// found, and no other error.
pub fn check_depends_closure(
    graph: &publet_graph::Graph,
    members: &[String],
) -> Result<(), ManifestError> {
    let present: std::collections::BTreeSet<&str> = members.iter().map(String::as_str).collect();
    for member in members {
        let Ok(cid) = member.parse::<Cid>() else {
            continue;
        };
        let Ok(closure) = graph.depends_closure(&cid) else {
            continue;
        };
        for dependency in closure {
            let text = dependency.to_string();
            if !present.contains(text.as_str()) {
                return Err(ManifestError::NotClosed { cid: text });
            }
        }
    }
    Ok(())
}

/// Check that every member's closure under `kind` (`translates` or
/// `equivalent`) is inside the domain, transitively.
///
/// Both relations say that two objects express one claim. A domain that holds
/// one side without the other gives a partial view of the claim, and nothing
/// tells its reader so. Section 14.5 names the same gap for a `disputes`
/// published in another domain. Closing it for `disputes`, `evidence` or
/// `supports` would have no bound, since anyone may write one. A translation or
/// an equivalence is usually written by the claim's own author, so requiring it
/// stays affordable.
///
/// The check is transitive: if A is equivalent to B, and B to C, all three are
/// one claim. It follows a relation from either side, because `from` and `to`
/// say how the relation was written and not which object needs the other.
///
/// # Complexity
///
/// O(m + e) lookups for m members and the e relations of that kind they have.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_domain::{ManifestError, check_equivalence_closure};
/// use publet_graph::{Graph, RelationKind};
///
/// // Adds an object by one author to `graph`, and returns its identifier.
/// fn add(graph: &mut Graph, kind: &str, fields: &[(&str, Value)]) -> Result<Cid, Box<dyn std::error::Error>> {
///     let author = Cid::of(b"the author's key object", HashAlg::DEFAULT).to_string();
///     let mut builder = Object::builder(kind, &author).created("2026-10-05T00:00:00Z");
///     for (name, value) in fields {
///         builder = builder.field(name, value.clone());
///     }
///     let bytes = builder.build()?;
///     let cid = Cid::of(&bytes, HashAlg::DEFAULT);
///     graph.insert(&cid, Object::parse(&bytes)?.verify(&cid)?)?;
///     Ok(cid)
/// }
/// let text = |text: &str| Value::Text(text.to_owned());
///
/// let mut graph = Graph::new();
/// let english = add(&mut graph, "claim.prose", &[
///     ("class", text("definitional")),
///     ("lang", text("en")),
///     ("content", text("tide: the rise and fall of the sea")),
/// ])?;
/// let danish = add(&mut graph, "claim.prose", &[
///     ("class", text("definitional")),
///     ("lang", text("da")),
///     ("content", text("tidevand: havets stigen og falden")),
/// ])?;
/// add(&mut graph, "claim.relation", &[
///     ("kind", text("translates")),
///     ("from", text(&danish.to_string())),
///     ("to", text(&english.to_string())),
/// ])?;
///
/// let kind = RelationKind::Translates;
/// check_equivalence_closure(&graph, &[english.to_string(), danish.to_string()], kind)?;
///
/// // The translation is missed from either side.
/// let partial = check_equivalence_closure(&graph, &[english.to_string()], kind);
/// assert_eq!(partial, Err(ManifestError::NotClosed { cid: danish.to_string() }));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`ManifestError::NotClosed`] naming the first absent member found,
/// and no other error.
pub fn check_equivalence_closure(
    graph: &publet_graph::Graph,
    members: &[String],
    kind: publet_graph::RelationKind,
) -> Result<(), ManifestError> {
    let present: std::collections::BTreeSet<&str> = members.iter().map(String::as_str).collect();
    let mut seen = std::collections::BTreeSet::new();
    let mut queue: std::collections::VecDeque<String> = members.iter().cloned().collect();
    while let Some(current) = queue.pop_front() {
        if !seen.insert(current.clone()) {
            continue;
        }
        let Ok(cid) = current.parse::<Cid>() else {
            continue;
        };
        for other in graph
            .out(kind, &cid)
            .into_iter()
            .chain(graph.incoming(kind, &cid))
        {
            if !present.contains(other.as_str()) {
                return Err(ManifestError::NotClosed { cid: other });
            }
            queue.push_back(other);
        }
    }
    Ok(())
}
