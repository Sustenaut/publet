//! Assumed accountability and machine-proposed objects
//! (Sections 10.7 and 7.4).
//!
//! Two mechanisms that look unrelated and share a discipline: both let
//! something outside the graph bear on it without acquiring authority
//! inside it.

use publet_core::{Cid, Object, cbor::Value};

/// What an assumer knows about the key they stand behind (Section 10.7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Basis {
    /// A person holds the link in memory. They can be compelled, and no
    /// protocol rule protects them; the contribution here is limited to
    /// not writing the link down.
    IdentityKnownToMe,
    /// The assumer has reviewed the work rather than knowing the author.
    WorkReviewedByMe,
    /// An institution stands behind it.
    Institutional,
}

impl Basis {
    /// Resolve the identifier used in an annotation.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Basis;
    ///
    /// assert_eq!(Basis::from_id("work-reviewed-by-me"), Some(Basis::WorkReviewedByMe));
    /// // An identifier the protocol does not define is no basis at all.
    /// assert_eq!(Basis::from_id("trust-me"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "identity-known-to-me" => Self::IdentityKnownToMe,
            "work-reviewed-by-me" => Self::WorkReviewedByMe,
            "institutional" => Self::Institutional,
            _ => return None,
        })
    }

    /// The identifier used in an annotation.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Basis;
    ///
    /// assert_eq!(Basis::Institutional.id(), "institutional");
    /// assert_eq!(Basis::from_id(Basis::Institutional.id()), Some(Basis::Institutional));
    /// ```
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::IdentityKnownToMe => "identity-known-to-me",
            Self::WorkReviewedByMe => "work-reviewed-by-me",
            Self::Institutional => "institutional",
        }
    }
}

/// A key publicly standing behind another key's output.
///
/// Published rather than hidden, and that is the whole design. Recording
/// the link and encrypting it would manufacture a compellable, permanently
/// replicated artifact where none existed, while giving the protected
/// person nothing this does not. The secret that cannot be seized is the
/// one that was never written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Assumption {
    /// The key doing the vouching.
    pub assumer: Cid,
    /// The key vouched for.
    pub assumed: Cid,
    /// What the assumer is going on.
    pub basis: Basis,
}

impl Assumption {
    /// Read an assumption from a verified annotation object.
    ///
    /// Returns `None` for any other annotation, and for one whose target is
    /// not a CID or whose `grounds` is not a [`Basis`].
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Assumption, Basis};
    ///
    /// let assumer = Cid::of(b"a named researcher", HashAlg::DEFAULT);
    /// let pseudonym = Cid::of(b"a pseudonymous key", HashAlg::DEFAULT);
    /// let grounds = Value::Text("work-reviewed-by-me".into());
    /// let bytes = Object::builder("claim.annotation", &assumer.to_string())
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("kind", Value::Text("assumes-accountability".into()))
    ///     .field("target", Value::Text(pseudonym.to_string()))
    ///     .field("value", Value::Map(BTreeMap::from([("grounds".to_owned(), grounds)])))
    ///     .build()?;
    /// let verified = Object::parse(&bytes)?.verify(&Cid::of(&bytes, HashAlg::DEFAULT))?;
    ///
    /// let assumption = Assumption::from_object(verified.object()).expect("an assumption");
    /// assert_eq!(assumption.assumer, assumer);
    /// assert_eq!(assumption.assumed, pseudonym);
    /// assert_eq!(assumption.basis, Basis::WorkReviewedByMe);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn from_object(object: &Object) -> Option<Self> {
        let body = object.body();
        if body.get("kind").and_then(Value::as_text)? != "assumes-accountability" {
            return None;
        }
        Some(Self {
            assumer: object.author().clone(),
            assumed: body.get("target").and_then(Value::as_text)?.parse().ok()?,
            basis: body
                .get("value")
                .and_then(|v| v.get("grounds"))
                .and_then(Value::as_text)
                .and_then(Basis::from_id)?,
        })
    }
}

/// What a machine-assisted judgement found (Section 7.4).
///
/// Advisory by construction. Nothing in the evaluation layer reads a triage
/// annotation: redundancy under R10 is set containment over grounds
/// identifiers, a mechanical test, never a model's opinion that two
/// arguments are substantively the same.
///
/// A model judging novelty by similarity to an existing corpus is disposed
/// to classify heterodox arguments as restatements of refuted ones, and
/// will do so while reporting high aggregate accuracy, because accuracy is
/// dominated by the ordinary cases. Keeping it out of the evaluation path
/// bounds that; nothing prevents it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Triage {
    /// The object judged.
    pub target: Cid,
    /// What the model reported.
    pub finding: String,
    /// The model, version, prompt and inputs, so the run can be repeated.
    ///
    /// Required. Triage is *re-runnable*, not reproducible: model versions
    /// are withdrawn, sampling is stochastic, hardware differs. The
    /// disclosure makes it auditable, not verifiable, and the gap between
    /// those words is why it may not be presented as equivalent to a
    /// machine-checked proof.
    pub engine: String,
    /// The blob holding the unsigned draft objects the finding proposes,
    /// such as a concept and its memberships, for a reviewer to sign.
    /// Until a key signs them they are not objects (R14).
    pub candidate: Option<Cid>,
}

impl Triage {
    /// Read a triage annotation, requiring its disclosure block.
    ///
    /// Returns `None` when the engine is undeclared: an undisclosed
    /// machine judgement cannot be re-run, and one that cannot be re-run is
    /// an opinion wearing the shape of evidence. Also `None` when a
    /// `candidate` is present but is not a CID.
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Triage;
    ///
    /// let text = |s: &str| Value::Text(s.to_owned());
    /// let reviewer = Cid::of(b"a reviewer's key", HashAlg::DEFAULT);
    /// let target = Cid::of(b"the claim judged", HashAlg::DEFAULT);
    /// let triage = |value: BTreeMap<String, Value>| {
    ///     Object::builder("claim.annotation", &reviewer.to_string())
    ///         .created("2026-09-12T10:00:00Z")
    ///         .field("kind", text("triage"))
    ///         .field("target", text(&target.to_string()))
    ///         .field("value", Value::Map(value))
    ///         .build()
    /// };
    /// let engine = BTreeMap::from([
    ///     ("model".to_owned(), text("some-model")),
    ///     ("version".to_owned(), text("2026-08")),
    /// ]);
    ///
    /// let disclosed = triage(BTreeMap::from([
    ///     ("finding".to_owned(), text("restates an earlier claim")),
    ///     ("engine".to_owned(), Value::Map(engine)),
    /// ]))?;
    /// let found = Triage::from_object(Object::parse(&disclosed)?.peek()).expect("a triage");
    /// assert_eq!(found.target, target);
    /// assert_eq!(found.engine, "some-model 2026-08");
    /// assert_eq!(found.candidate, None);
    ///
    /// // The same finding with no engine named is not read at all.
    /// let undisclosed = triage(BTreeMap::from([
    ///     ("finding".to_owned(), text("restates an earlier claim")),
    /// ]))?;
    /// assert_eq!(Triage::from_object(Object::parse(&undisclosed)?.peek()), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn from_object(object: &Object) -> Option<Self> {
        let body = object.body();
        if body.get("kind").and_then(Value::as_text)? != "triage" {
            return None;
        }
        let value = body.get("value")?;
        let engine = value.get("engine")?;
        let model = engine.get("model").and_then(Value::as_text)?;
        let version = engine.get("version").and_then(Value::as_text)?;
        Some(Self {
            target: body.get("target").and_then(Value::as_text)?.parse().ok()?,
            finding: value.get("finding").and_then(Value::as_text)?.to_owned(),
            engine: format!("{model} {version}"),
            candidate: match value.get("candidate") {
                None => None,
                Some(c) => Some(c.as_text()?.parse().ok()?),
            },
        })
    }
}
