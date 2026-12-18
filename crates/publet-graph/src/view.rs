//! Typed views over the object types this crate indexes.
//!
//! An [`Object`] carries an untyped body. These views read the fields each
//! type is required to have, failing rather than defaulting when one is
//! absent, so a malformed object never enters the graph wearing a shape it
//! does not have.

use publet_core::{Cid, Object, cbor::Value};

use crate::GraphError;
use crate::data::{Column, Data, Source};
use crate::quantity::{Computes, Definition};

/// A claim class (Section 5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Class {
    /// A mathematical or logical statement, settled by proof checking.
    Formal,
    /// A claim about the observable world, settled by reproduction.
    Empirical,
    /// "X said Y", verified on the provenance of the attribution.
    Attributive,
    /// A stipulated meaning, described by usage rather than voted true.
    Definitional,
    /// An ought-claim. Not truth-apt.
    Normative,
    /// Poetry, fiction, testimony. Not truth-apt.
    Expressive,
    /// A primary-source record, verified on provenance and custody.
    Archival,
    /// An instruction or method, settled by reproduction reports.
    Procedural,
    /// An act done by asserting it. Not truth-apt: what it has instead of
    /// evidence is felicity conditions, which differ per kind.
    Performative,
}

impl Class {
    /// Resolve the identifier used in a claim body.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Class;
    ///
    /// assert_eq!(Class::from_id("empirical"), Some(Class::Empirical));
    /// // Identifiers are lowercase and matched exactly.
    /// assert_eq!(Class::from_id("Empirical"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "formal" => Self::Formal,
            "empirical" => Self::Empirical,
            "attributive" => Self::Attributive,
            "definitional" => Self::Definitional,
            "normative" => Self::Normative,
            "expressive" => Self::Expressive,
            "archival" => Self::Archival,
            "procedural" => Self::Procedural,
            "performative" => Self::Performative,
            _ => return None,
        })
    }

    /// The identifier used in a claim body.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Class;
    ///
    /// assert_eq!(Class::Archival.id(), "archival");
    /// assert_eq!(Class::from_id(Class::Archival.id()), Some(Class::Archival));
    /// ```
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Formal => "formal",
            Self::Empirical => "empirical",
            Self::Attributive => "attributive",
            Self::Definitional => "definitional",
            Self::Normative => "normative",
            Self::Expressive => "expressive",
            Self::Archival => "archival",
            Self::Procedural => "procedural",
            Self::Performative => "performative",
        }
    }

    /// Whether a verdict annotation may target a claim of this class.
    ///
    /// Section 5.2: `definitional`, `normative`, `expressive`, and
    /// `performative` are not truth-apt, and a verdict on one is a category
    /// error rather than a disagreement.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Class;
    ///
    /// assert!(Class::Empirical.accepts_verdict());
    /// // An ought-claim is not truth-apt, so a verdict on it is a category error.
    /// assert!(!Class::Normative.accepts_verdict());
    /// ```
    #[must_use]
    pub fn accepts_verdict(self) -> bool {
        !matches!(
            self,
            Self::Definitional | Self::Normative | Self::Expressive | Self::Performative
        )
    }

    /// Whether this class's content is itself the assertion (Section 5.7).
    ///
    /// The atomicity tests apply only here. The other four classes
    /// instruct, quote, record, or express, and "negating it yields exactly
    /// one coherent counter-claim" has no reading for any of them: a
    /// procedure does not negate, and negating an attribution denies that
    /// *X* said it, which says nothing about how many sentences *Y* has.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Class;
    ///
    /// assert!(Class::Formal.content_is_assertion());
    /// // Not truth-apt, but still an assertion, so atomicity applies.
    /// assert!(Class::Normative.content_is_assertion());
    /// // A procedure instructs rather than asserts.
    /// assert!(!Class::Procedural.content_is_assertion());
    /// ```
    #[must_use]
    pub fn content_is_assertion(self) -> bool {
        matches!(
            self,
            Self::Formal | Self::Empirical | Self::Definitional | Self::Normative
        )
    }

    /// Whether a verdict on this class is confined to provenance.
    ///
    /// Section 5.2: for `attributive` and `archival`, a verdict speaks to
    /// whether the attribution or the custody chain holds, never to whether
    /// the quoted or archived content is true. That claim is made by
    /// publishing an `empirical` claim asserting it, and contesting that.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Class;
    ///
    /// assert!(Class::Attributive.verdict_confined_to_provenance());
    /// assert!(!Class::Empirical.verdict_confined_to_provenance());
    /// ```
    #[must_use]
    pub fn verdict_confined_to_provenance(self) -> bool {
        matches!(self, Self::Attributive | Self::Archival)
    }
}

/// A claim (Section 5).
#[derive(Debug, Clone)]
pub struct ProseClaim {
    cid: Cid,
    class: Class,
    lang: String,
    content: String,
    depends: Vec<Cid>,
    data: Option<Data>,
    sources: Vec<Source>,
    defines: Option<Definition>,
    computes: Option<Computes>,
}

impl ProseClaim {
    /// Read a claim from a verified object.
    ///
    /// # Errors
    ///
    /// Returns [`GraphError`] if the object is not a claim or if a required
    /// body field is absent or ill-typed.
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    ///
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Class, GraphError, ProseClaim};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// // An empirical claim must name how it is repeated (Section 5.5).
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("empirical".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Relapse fell by a third.".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// assert!(matches!(
    ///     ProseClaim::from_object(cid, &object),
    ///     Err(GraphError::EmpiricalWithoutMethod)
    /// ));
    ///
    /// let method = Cid::of(b"a method claim", HashAlg::Sha2_256);
    /// let evidence = BTreeMap::from([
    ///     ("kind".to_owned(), Value::Text("claim".into())),
    ///     ("role".to_owned(), Value::Text("method".into())),
    ///     ("ref".to_owned(), Value::Text(method.to_string())),
    /// ]);
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("empirical".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Relapse fell by a third.".into()))
    ///     .field("evidence", Value::Array(vec![Value::Map(evidence)]))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.class(), Class::Empirical);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_object(cid: Cid, object: &Object) -> Result<Self, GraphError> {
        if object.kind() != "claim.prose" {
            return Err(GraphError::WrongKind {
                expected: "claim.prose",
                found: object.kind().to_owned(),
            });
        }
        let body = object.body();
        let class_id = text(body.get("class"), "class")?;
        let class = Class::from_id(&class_id).ok_or_else(|| GraphError::UnknownClass {
            found: class_id.clone(),
        })?;
        let depends = match body.get("depends") {
            Some(Value::Array(items)) => items
                .iter()
                .map(|v| {
                    v.as_text()
                        .ok_or(GraphError::BadField {
                            field: "depends",
                            expected: "an array of CID strings",
                        })
                        .and_then(|t| {
                            t.parse::<Cid>().map_err(|_| GraphError::BadField {
                                field: "depends",
                                expected: "an array of CID strings",
                            })
                        })
                })
                .collect::<Result<Vec<_>, _>>()?,
            Some(_) => {
                return Err(GraphError::BadField {
                    field: "depends",
                    expected: "an array",
                });
            }
            None => Vec::new(),
        };
        // Section 5.5: a measurement without a reproducible method is a
        // report of an experience. Requiring the method object makes its
        // absence visible rather than assumed.
        if class == Class::Empirical {
            // Section 5.5: exactly one identifier says how the claim is
            // repeated -- a method, or for computed values a derivation.
            match how_repeated(body.get("evidence")) {
                (0, 0) => return Err(GraphError::EmpiricalWithoutMethod),
                (1, 0) | (0, 1) => {}
                _ => return Err(GraphError::AmbiguousMethod),
            }
        }

        let data = body.get("data").map(Data::from_value).transpose()?;
        let sources = crate::data::sources(body.get("evidence"))?;
        // Section 5.5: a value read from another claim presupposes it, and
        // listing it in `depends` is what lets the closure that walks
        // definitions also walk a figure back to its inputs.
        for source in &sources {
            if source.kind == "claim" && !depends.iter().any(|d| d.to_string() == source.reference)
            {
                return Err(GraphError::SourceNotInDepends {
                    claim: source.reference.clone(),
                });
            }
        }

        // Section 5.9: units, kinds and measures are presupposed by every
        // value that uses them, and a kind by every concept narrowing it,
        // so they sit in the dependency closure.
        let defines = reserved(body.get("defines"), "defines", class, Class::Definitional)?
            .map(Definition::from_value)
            .transpose()?;
        let computes = reserved(body.get("computes"), "computes", class, Class::Procedural)?
            .map(Computes::from_value)
            .transpose()?;
        // Section 5.9.6: a row says which singular it is about, and so
        // presupposes it.
        let about: Vec<Cid> = data
            .as_ref()
            .map(|d| d.about().into_iter().map(|(_, c)| c).collect())
            .unwrap_or_default();
        let mut cited: Vec<(&'static str, &Cid)> = Vec::new();
        if let Some(Data::Table { columns, .. }) = &data {
            cited.extend(columns.iter().flat_map(Column::cited));
        }
        cited.extend(about.iter().map(|c| ("data.rows.about", c)));
        if let Some(c) = &computes {
            cited.extend(c.kinds().map(|k| ("computes", k)));
        }
        if let Some(d) = &defines {
            cited.extend(d.cited());
        }
        if let Some(c) = &computes {
            cited.extend(
                c.defaults()
                    .map(|d| ("computes.solves.optional.default", d)),
            );
        }
        if let Some((field, claim)) = cited.into_iter().find(|(_, c)| !depends.contains(c)) {
            return Err(GraphError::QuantityNotInDepends {
                field,
                claim: claim.to_string(),
            });
        }

        Ok(Self {
            cid,
            class,
            lang: text(body.get("lang"), "lang")?,
            content: text(body.get("content"), "content")?,
            depends,
            data,
            sources,
            defines,
            computes,
        })
    }

    /// The values this claim is about, if it carries any (Section 5.8).
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    ///
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Data, ProseClaim};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let blob = Cid::of(b"date,count\n2026-10-01,4\n", HashAlg::Sha2_256);
    /// let file = BTreeMap::from([
    ///     ("media".to_owned(), Value::Text("text/csv".into())),
    ///     ("ref".to_owned(), Value::Text(blob.to_string())),
    ///     ("size".to_owned(), Value::Uint(24)),
    /// ]);
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("archival".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("The registry's October intake log.".into()))
    ///     .field("data", Value::Map(file))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.data().and_then(Data::blob), Some((&blob, 24)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn data(&self) -> Option<&Data> {
        self.data.as_ref()
    }

    /// Where those values were read from (Section 5.5).
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    ///
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let source = BTreeMap::from([
    ///     ("role".to_owned(), Value::Text("source".into())),
    ///     ("kind".to_owned(), Value::Text("external".into())),
    ///     ("ref".to_owned(), Value::Text("https://example.org/registry".into())),
    ///     ("revision".to_owned(), Value::Text("2026-10-01".into())),
    /// ]);
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("archival".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Four intakes on 1 October.".into()))
    ///     .field("evidence", Value::Array(vec![Value::Map(source)]))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// let sources = claim.sources();
    /// assert_eq!(sources.len(), 1);
    /// assert_eq!(sources[0].reference, "https://example.org/registry");
    /// assert_eq!(sources[0].revision.as_deref(), Some("2026-10-01"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn sources(&self) -> &[Source] {
        &self.sources
    }

    /// What a `definitional` claim defines, in checkable form (Section
    /// 5.9.1).
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    ///
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Definition, ProseClaim};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let dimension = BTreeMap::from([
    ///     ("sort".to_owned(), Value::Text("dimension".into())),
    ///     ("symbol".to_owned(), Value::Text("{tray}".into())),
    /// ]);
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("definitional".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("{tray}: a count of seed trays.".into()))
    ///     .field("defines", Value::Map(dimension))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.defines().map(Definition::term), Some("{tray}"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn defines(&self) -> Option<&Definition> {
        self.defines.as_ref()
    }

    /// What a calculation takes and gives (Section 5.9.5).
    ///
    /// # Example
    ///
    /// ```
    /// use std::collections::BTreeMap;
    ///
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let mass = Cid::of(b"the kind mass", HashAlg::Sha2_256);
    /// let force = Cid::of(b"the kind force", HashAlg::Sha2_256);
    /// let slot = |name: &str, kind: &Cid| {
    ///     Value::Map(BTreeMap::from([
    ///         ("name".to_owned(), Value::Text(name.into())),
    ///         ("kind".to_owned(), Value::Text(kind.to_string())),
    ///     ]))
    /// };
    /// let computes = BTreeMap::from([
    ///     ("inputs".to_owned(), Value::Array(vec![slot("mass", &mass)])),
    ///     ("outputs".to_owned(), Value::Array(vec![slot("weight", &force)])),
    /// ]);
    /// // Every kind the calculation names must also be in `depends`.
    /// let depends = Value::Array(vec![
    ///     Value::Text(mass.to_string()),
    ///     Value::Text(force.to_string()),
    /// ]);
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("procedural".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Weight is mass times standard gravity.".into()))
    ///     .field("depends", depends)
    ///     .field("computes", Value::Map(computes))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// let signature = claim.computes().ok_or("a procedural claim with `computes`")?;
    /// assert_eq!(signature.inputs, vec![("mass".to_owned(), mass)]);
    /// assert_eq!(signature.outputs, vec![("weight".to_owned(), force)]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn computes(&self) -> Option<&Computes> {
        self.computes.as_ref()
    }

    /// This claim's identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("normative".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Trials should publish protocols.".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid.clone(), &object)?;
    /// assert_eq!(claim.cid(), &cid);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn cid(&self) -> &Cid {
        &self.cid
    }

    /// The claim class.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Class, ProseClaim};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("normative".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Trials should publish protocols.".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.class(), Class::Normative);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn class(&self) -> Class {
        self.class
    }

    /// The BCP 47 language tag.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("normative".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Trials should publish protocols.".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.lang(), "en");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn lang(&self) -> &str {
        &self.lang
    }

    /// The assertion.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("normative".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Trials should publish protocols.".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.content(), "Trials should publish protocols.");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Claims whose meaning this one presupposes.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let earlier = Cid::of(b"an earlier claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("normative".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("Trials should publish protocols.".into()))
    ///     .field("depends", Value::Array(vec![Value::Text(earlier.to_string())]))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// assert_eq!(claim.depends(), [earlier]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn depends(&self) -> &[Cid] {
        &self.depends
    }

    /// The terms a `definitional` claim defines: one, or for a family one
    /// per code.
    ///
    /// Section 9.2 refers to `term(D)` without saying how it is obtained.
    /// This implementation reads `ext["term"]` when present, and otherwise
    /// takes the text before the first colon in `content`, which is the
    /// shape the specification's own example uses:
    ///
    /// ```text
    /// quantum (adj., physics): pertaining to the discrete quantization ...
    /// ```
    ///
    /// A parenthesized qualifier is dropped, so `quantum (adj., physics)`
    /// and `quantum (n.)` yield the same term and are therefore comparable
    /// -- which is the point of the computation. Returns nothing for classes
    /// other than `definitional`, and for a singular (Section 5.9.6) or an
    /// edition (Section 5.9.1).
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::ProseClaim;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("claim.prose", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("class", Value::Text("definitional".into()))
    ///     .field("lang", Value::Text("en".into()))
    ///     .field("content", Value::Text("quantum (adj., physics): discretely quantized".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let claim = ProseClaim::from_object(cid, &object)?;
    /// // The qualifier in parentheses is dropped.
    /// assert_eq!(claim.terms(&object), vec!["quantum"]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn terms(&self, object: &Object) -> Vec<String> {
        if self.class != Class::Definitional {
            return Vec::new();
        }
        // Section 5.9.1: a definition carrying `defines` goes by its own
        // symbol, name or codes. A singular defines a thing, not a term, so
        // two basements of one name are two things rather than a divergence.
        if let Some(d) = &self.defines {
            return d
                .terms()
                .into_iter()
                .map(|t| t.trim().to_lowercase())
                .collect();
        }
        if let Some(ext) = object.ext()
            && let Some(Value::Text(t)) = ext.get("term")
        {
            return vec![t.trim().to_lowercase()];
        }
        let head = self.content.split(':').next().unwrap_or_default();
        let without_qualifier = head.split('(').next().unwrap_or(head);
        let trimmed = without_qualifier.trim();
        if trimmed.is_empty() {
            Vec::new()
        } else {
            vec![trimmed.to_lowercase()]
        }
    }
}

/// How many evidence entries have `role: "method"`, and how many
/// `role: "derivation"`.
fn how_repeated(evidence: Option<&Value>) -> (usize, usize) {
    let Some(Value::Array(entries)) = evidence else {
        return (0, 0);
    };
    let count = |role: &str| {
        entries
            .iter()
            .filter(|entry| entry.get("role").and_then(Value::as_text) == Some(role))
            .count()
    };
    (count("method"), count("derivation"))
}

/// A field only `owner` claims may carry, if present.
fn reserved<'a>(
    value: Option<&'a Value>,
    field: &'static str,
    class: Class,
    owner: Class,
) -> Result<Option<&'a Value>, GraphError> {
    match value {
        Some(_) if class != owner => Err(GraphError::FieldOnWrongClass {
            field,
            class: owner.id(),
        }),
        v => Ok(v),
    }
}

fn text(value: Option<&Value>, field: &'static str) -> Result<String, GraphError> {
    match value {
        Some(Value::Text(s)) => Ok(s.clone()),
        Some(_) => Err(GraphError::BadField {
            field,
            expected: "a text string",
        }),
        None => Err(GraphError::MissingField { field }),
    }
}

/// What a key declares itself to be (Section 10.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Principal {
    /// A person. Only human principals may author, be counted toward a
    /// replication floor, or hold stewardship (R11).
    Human,
    /// An organization. It may sign, fund, and operate infrastructure.
    Organization,
    /// An automated system.
    Automated,
}

impl Principal {
    /// Resolve the identifier used in a key object.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Principal;
    ///
    /// assert_eq!(Principal::from_id("human"), Some(Principal::Human));
    /// assert_eq!(Principal::from_id("person"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "human" => Self::Human,
            "organization" => Self::Organization,
            "automated" => Self::Automated,
            _ => return None,
        })
    }

    /// The identifier used in a key object.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Principal;
    ///
    /// assert_eq!(Principal::Organization.id(), "organization");
    /// let organization = Principal::Organization;
    /// assert_eq!(Principal::from_id(organization.id()), Some(organization));
    /// ```
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Organization => "organization",
            Self::Automated => "automated",
        }
    }

    /// Whether this principal may author and be counted.
    ///
    /// Institutions are immortal and humans are not. An organizational key
    /// accrues merit indefinitely and compounds authority across
    /// generations of staff who bear none of the consequences, so only
    /// human principals carry authorship weight (R11).
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::Principal;
    ///
    /// assert!(Principal::Human.is_human());
    /// assert!(!Principal::Organization.is_human());
    /// assert!(!Principal::Automated.is_human());
    /// ```
    #[must_use]
    pub fn is_human(self) -> bool {
        matches!(self, Self::Human)
    }
}

/// A key object (Section 10.1).
#[derive(Debug, Clone)]
pub struct Key {
    cid: Cid,
    principal: Principal,
}

impl Key {
    /// Read a key from a verified object.
    ///
    /// # Errors
    ///
    /// Returns [`GraphError`] if the object is not a key, or if `principal`
    /// is absent or unrecognized. The field is required because every rule
    /// that turns on who may author depends on it, and a key that declines
    /// to say is a key no rule can be applied to.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{GraphError, Key, Principal};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let read = |principal: &str| -> Result<Key, Box<dyn std::error::Error>> {
    ///     let bytes = Object::builder("key", &author)
    ///         .created("2026-10-05T00:00:00Z")
    ///         .field("principal", Value::Text(principal.into()))
    ///         .build()?;
    ///     let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    ///     let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    ///     Ok(Key::from_object(cid, &object)?)
    /// };
    /// assert_eq!(read("human")?.principal(), Principal::Human);
    ///
    /// let refused = read("robot").unwrap_err();
    /// assert!(matches!(
    ///     refused.downcast_ref::<GraphError>(),
    ///     Some(GraphError::UnknownPrincipal { .. })
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_object(cid: Cid, object: &Object) -> Result<Self, GraphError> {
        if object.kind() != "key" {
            return Err(GraphError::WrongKind {
                expected: "key",
                found: object.kind().to_owned(),
            });
        }
        let declared = text(object.body().get("principal"), "principal")?;
        let principal =
            Principal::from_id(&declared).ok_or_else(|| GraphError::UnknownPrincipal {
                found: declared.clone(),
            })?;
        Ok(Self { cid, principal })
    }

    /// This key's identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Key, Principal};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("key", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("principal", Value::Text("organization".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let key = Key::from_object(cid.clone(), &object)?;
    /// assert_eq!(key.cid(), &cid);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn cid(&self) -> &Cid {
        &self.cid
    }

    /// What the key declares itself to be.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Key, Principal};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let bytes = Object::builder("key", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("principal", Value::Text("organization".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let key = Key::from_object(cid, &object)?;
    /// assert_eq!(key.principal(), Principal::Organization);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn principal(&self) -> Principal {
        self.principal
    }
}

/// A relation kind (Section 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum RelationKind {
    /// `from` replaces `to`. Acyclic; constitutes lineage.
    Supersedes,
    /// `from` translates `to`.
    Translates,
    /// `from` implements the interface `to`. Acyclic; `from` and `to`
    /// need not be signed claim objects (Section 6.2).
    Implements,
    /// `from` presupposes `to`. Acyclic.
    Depends,
    /// `from` argues against `to`.
    Disputes,
    /// `from` argues for `to`.
    Supports,
    /// `from` and `to` express the same claim.
    Equivalent,
    /// The signer withdraws a prior assertion.
    Retracts,
    /// `from` copies or adapts `to`. Acyclic.
    DerivedFrom,
    /// `from` authorizes `to` to continue a line of work.
    Delegates,
}

impl RelationKind {
    /// Resolve the identifier used in a relation body.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::RelationKind;
    ///
    /// assert_eq!(RelationKind::from_id("derived-from"), Some(RelationKind::DerivedFrom));
    /// assert_eq!(RelationKind::from_id("derived_from"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "supersedes" => Self::Supersedes,
            "translates" => Self::Translates,
            "implements" => Self::Implements,
            "depends" => Self::Depends,
            "disputes" => Self::Disputes,
            "supports" => Self::Supports,
            "equivalent" => Self::Equivalent,
            "retracts" => Self::Retracts,
            "derived-from" => Self::DerivedFrom,
            "delegates" => Self::Delegates,
            _ => return None,
        })
    }

    /// The identifier used in a relation body.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::RelationKind;
    ///
    /// assert_eq!(RelationKind::DerivedFrom.id(), "derived-from");
    /// assert_eq!(
    ///     RelationKind::from_id(RelationKind::Supports.id()),
    ///     Some(RelationKind::Supports)
    /// );
    /// ```
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Supersedes => "supersedes",
            Self::Translates => "translates",
            Self::Implements => "implements",
            Self::Depends => "depends",
            Self::Disputes => "disputes",
            Self::Supports => "supports",
            Self::Equivalent => "equivalent",
            Self::Retracts => "retracts",
            Self::DerivedFrom => "derived-from",
            Self::Delegates => "delegates",
        }
    }

    /// Whether an edge of this kind closing a cycle must be rejected.
    ///
    /// Section 6: relations may form cycles in general -- mutual dispute is
    /// ordinary disagreement and `equivalent` cycles are how classes form.
    /// These four express a lineage or a presupposition, which a cycle
    /// would make incoherent -- `implements` closing a cycle would make
    /// one thing both an interface's contract and a satisfier of it.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::RelationKind;
    ///
    /// assert!(RelationKind::Depends.is_acyclic());
    /// // Mutual dispute is ordinary disagreement.
    /// assert!(!RelationKind::Disputes.is_acyclic());
    /// ```
    #[must_use]
    pub fn is_acyclic(self) -> bool {
        matches!(
            self,
            Self::Supersedes | Self::Implements | Self::Depends | Self::DerivedFrom
        )
    }

    /// The claim class this kind carries (Sections 5.2 and 6).
    ///
    /// A relation does not declare a class the way a prose claim does,
    /// because its `kind` already fixes what is being asserted; declaring
    /// it again per object would only create something to disagree with.
    /// Everything that follows from a class -- above all which judgements
    /// are admissible -- then applies here through one rule rather than a
    /// second one written for relations.
    ///
    /// The `performative` ones are exactly those carrying a felicity
    /// condition on who may assert them, which is not a coincidence: only
    /// the party who made an assertion can withdraw or supersede it, and
    /// asserting a dispute is what disputes.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_graph::{Class, RelationKind};
    ///
    /// assert_eq!(RelationKind::Implements.class(), Class::Empirical);
    /// assert_eq!(RelationKind::Retracts.class(), Class::Performative);
    /// // So a verdict may judge an `implements` edge but not a retraction.
    /// assert!(RelationKind::Implements.class().accepts_verdict());
    /// assert!(!RelationKind::Retracts.class().accepts_verdict());
    /// ```
    #[must_use]
    pub fn class(self) -> Class {
        match self {
            Self::Implements | Self::Translates => Class::Empirical,
            Self::Depends | Self::Equivalent => Class::Definitional,
            Self::DerivedFrom => Class::Attributive,
            Self::Supersedes
            | Self::Retracts
            | Self::Delegates
            | Self::Disputes
            | Self::Supports => Class::Performative,
        }
    }
}

/// A relation (Section 6).
#[derive(Debug, Clone)]
pub struct Relation {
    cid: Cid,
    author: Cid,
    kind: RelationKind,
    from: Cid,
    to: Cid,
}

impl Relation {
    /// Read a relation from a verified object.
    ///
    /// # Errors
    ///
    /// Returns [`GraphError`] if the object is not a relation or if a
    /// required body field is absent, ill-typed, or an unknown kind.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{GraphError, Relation, RelationKind};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let newer = Cid::of(b"the newer claim", HashAlg::Sha2_256);
    /// let older = Cid::of(b"the older claim", HashAlg::Sha2_256);
    /// let read = |kind: &str| -> Result<Relation, Box<dyn std::error::Error>> {
    ///     let bytes = Object::builder("claim.relation", &author)
    ///         .created("2026-10-05T00:00:00Z")
    ///         .field("kind", Value::Text(kind.into()))
    ///         .field("from", Value::Text(newer.to_string()))
    ///         .field("to", Value::Text(older.to_string()))
    ///         .build()?;
    ///     let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    ///     let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    ///     Ok(Relation::from_object(cid, &object)?)
    /// };
    /// assert_eq!(read("supersedes")?.kind(), RelationKind::Supersedes);
    ///
    /// let refused = read("replaces").unwrap_err();
    /// assert!(matches!(
    ///     refused.downcast_ref::<GraphError>(),
    ///     Some(GraphError::UnknownKind { .. })
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_object(cid: Cid, object: &Object) -> Result<Self, GraphError> {
        if object.kind() != "claim.relation" {
            return Err(GraphError::WrongKind {
                expected: "claim.relation",
                found: object.kind().to_owned(),
            });
        }
        let body = object.body();
        let kind_id = text(body.get("kind"), "kind")?;
        let kind = RelationKind::from_id(&kind_id).ok_or_else(|| GraphError::UnknownKind {
            found: kind_id.clone(),
        })?;
        Ok(Self {
            cid,
            author: object.author().clone(),
            kind,
            from: cid_field(body.get("from"), "from")?,
            to: cid_field(body.get("to"), "to")?,
        })
    }

    /// This relation's identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Relation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let newer = Cid::of(b"the newer claim", HashAlg::Sha2_256);
    /// let older = Cid::of(b"the older claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.relation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("supersedes".into()))
    ///     .field("from", Value::Text(newer.to_string()))
    ///     .field("to", Value::Text(older.to_string()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let relation = Relation::from_object(cid.clone(), &object)?;
    /// assert_eq!(relation.cid(), &cid);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn cid(&self) -> &Cid {
        &self.cid
    }

    /// The key that authored the relation.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Relation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let newer = Cid::of(b"the newer claim", HashAlg::Sha2_256);
    /// let older = Cid::of(b"the older claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.relation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("supersedes".into()))
    ///     .field("from", Value::Text(newer.to_string()))
    ///     .field("to", Value::Text(older.to_string()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let relation = Relation::from_object(cid, &object)?;
    /// assert_eq!(relation.author().to_string(), author);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn author(&self) -> &Cid {
        &self.author
    }

    /// The relation kind.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Relation, RelationKind};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let newer = Cid::of(b"the newer claim", HashAlg::Sha2_256);
    /// let older = Cid::of(b"the older claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.relation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("supersedes".into()))
    ///     .field("from", Value::Text(newer.to_string()))
    ///     .field("to", Value::Text(older.to_string()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let relation = Relation::from_object(cid, &object)?;
    /// assert_eq!(relation.kind(), RelationKind::Supersedes);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn kind(&self) -> RelationKind {
        self.kind
    }

    /// The subject of the assertion.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Relation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let newer = Cid::of(b"the newer claim", HashAlg::Sha2_256);
    /// let older = Cid::of(b"the older claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.relation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("supersedes".into()))
    ///     .field("from", Value::Text(newer.to_string()))
    ///     .field("to", Value::Text(older.to_string()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let relation = Relation::from_object(cid, &object)?;
    /// assert_eq!(relation.from(), &newer);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn from(&self) -> &Cid {
        &self.from
    }

    /// The object of the assertion.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Relation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let newer = Cid::of(b"the newer claim", HashAlg::Sha2_256);
    /// let older = Cid::of(b"the older claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.relation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("supersedes".into()))
    ///     .field("from", Value::Text(newer.to_string()))
    ///     .field("to", Value::Text(older.to_string()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let relation = Relation::from_object(cid, &object)?;
    /// assert_eq!(relation.to(), &older);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to(&self) -> &Cid {
        &self.to
    }
}

fn cid_field(value: Option<&Value>, field: &'static str) -> Result<Cid, GraphError> {
    let text = text(value, field)?;
    text.parse().map_err(|_| GraphError::BadField {
        field,
        expected: "a CID string",
    })
}

/// An annotation (Section 7).
#[derive(Debug, Clone)]
pub struct Annotation {
    cid: Cid,
    author: Cid,
    kind: String,
    target: Cid,
    aspect: Option<String>,
}

impl Annotation {
    /// Read an annotation from a verified object.
    ///
    /// # Errors
    ///
    /// Returns [`GraphError`] if the object is not an annotation or if a
    /// required body field is absent or ill-typed.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Annotation, GraphError};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.annotation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("verdict".into()))
    ///     .field("target", Value::Text(target.to_string()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let annotation = Annotation::from_object(cid.clone(), &object)?;
    /// assert_eq!(annotation.target(), &target);
    ///
    /// // The same object is not a relation.
    /// assert!(matches!(
    ///     publet_graph::Relation::from_object(cid, &object),
    ///     Err(GraphError::WrongKind { .. })
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_object(cid: Cid, object: &Object) -> Result<Self, GraphError> {
        if object.kind() != "claim.annotation" {
            return Err(GraphError::WrongKind {
                expected: "claim.annotation",
                found: object.kind().to_owned(),
            });
        }
        let body = object.body();
        Ok(Self {
            cid,
            author: object.author().clone(),
            kind: text(body.get("kind"), "kind")?,
            target: cid_field(body.get("target"), "target")?,
            aspect: match body.get("aspect") {
                Some(Value::Text(s)) => Some(s.clone()),
                Some(_) => {
                    return Err(GraphError::BadField {
                        field: "aspect",
                        expected: "a text string",
                    });
                }
                None => None,
            },
        })
    }

    /// This annotation's identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Annotation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.annotation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("verdict".into()))
    ///     .field("target", Value::Text(target.to_string()))
    ///     .field("aspect", Value::Text("method".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let annotation = Annotation::from_object(cid.clone(), &object)?;
    /// assert_eq!(annotation.cid(), &cid);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn cid(&self) -> &Cid {
        &self.cid
    }

    /// The key that authored the annotation.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Annotation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.annotation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("verdict".into()))
    ///     .field("target", Value::Text(target.to_string()))
    ///     .field("aspect", Value::Text("method".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let annotation = Annotation::from_object(cid, &object)?;
    /// assert_eq!(annotation.author().to_string(), author);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn author(&self) -> &Cid {
        &self.author
    }

    /// The annotation kind.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Annotation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.annotation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("verdict".into()))
    ///     .field("target", Value::Text(target.to_string()))
    ///     .field("aspect", Value::Text("method".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let annotation = Annotation::from_object(cid, &object)?;
    /// assert_eq!(annotation.kind(), "verdict");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The claim class this kind carries (Sections 5.2 and 7.1).
    ///
    /// As with a relation, the kind fixes what is asserted, so the class
    /// follows from it rather than being declared. It is what decides
    /// whether the annotation may itself be judged: `settled` reports
    /// something observable and so can be contradicted, while a verdict
    /// performs a judgement and cannot be affirmed or denied in turn.
    ///
    /// An unrecognized kind has no class. Section 15 admits extension
    /// kinds, and refusing to guess at one is better than assuming it is
    /// judgeable.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::{Annotation, Class};
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let read = |kind: &str| -> Result<Annotation, Box<dyn std::error::Error>> {
    ///     let bytes = Object::builder("claim.annotation", &author)
    ///         .created("2026-10-05T00:00:00Z")
    ///         .field("kind", Value::Text(kind.into()))
    ///         .field("target", Value::Text(target.to_string()))
    ///         .build()?;
    ///     let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    ///     let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    ///     Ok(Annotation::from_object(cid, &object)?)
    /// };
    /// assert_eq!(read("settled")?.class(), Some(Class::Empirical));
    /// assert_eq!(read("verdict")?.class(), Some(Class::Performative));
    /// // An extension kind has no class.
    /// assert_eq!(read("x-example")?.class(), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn class(&self) -> Option<Class> {
        Some(match self.kind.as_str() {
            "settled" | "well-formed" | "attests" | "witnessed" => Class::Empirical,
            "assessment"
            | "verdict"
            | "critique"
            | "triage"
            | "resolution"
            | "trusts"
            | "assumes-accountability"
            | "published" => Class::Performative,
            "classifies" | "tagged" => Class::Definitional,
            "usage" | "affiliated" | "timestamped" => Class::Attributive,
            "personhood" => Class::Formal,
            _ => return None,
        })
    }

    /// What the annotation is about.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Annotation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.annotation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("verdict".into()))
    ///     .field("target", Value::Text(target.to_string()))
    ///     .field("aspect", Value::Text("method".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let annotation = Annotation::from_object(cid, &object)?;
    /// assert_eq!(annotation.target(), &target);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn target(&self) -> &Cid {
        &self.target
    }

    /// The narrowing aspect, if the annotation names one.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::Annotation;
    ///
    /// let author = Cid::of(b"author key", HashAlg::Sha2_256).to_string();
    /// let target = Cid::of(b"a claim", HashAlg::Sha2_256);
    /// let bytes = Object::builder("claim.annotation", &author)
    ///     .created("2026-10-05T00:00:00Z")
    ///     .field("kind", Value::Text("verdict".into()))
    ///     .field("target", Value::Text(target.to_string()))
    ///     .field("aspect", Value::Text("method".into()))
    ///     .build()?;
    /// let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    /// let object = Object::parse(&bytes)?.verify(&cid)?.into_inner();
    /// let annotation = Annotation::from_object(cid, &object)?;
    /// assert_eq!(annotation.aspect(), Some("method"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn aspect(&self) -> Option<&str> {
        self.aspect.as_deref()
    }
}
