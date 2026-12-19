//! `attestation/1`: a current signature over a corpus's legacy objects
//! (Section 15, Section 18.8).
//!
//! A legacy object is one named by `sha2-256`, and a legacy signature one
//! made with `ed25519`. Neither counts on its own once the corpus moves to
//! ML-DSA-87 and `sha2-384`: a legacy signature counts only when a current
//! signature attests it. An attestation does that for a whole corpus at
//! once. It binds each legacy identifier to the `sha2-384` digest of the
//! same bytes, so a reader that holds the bytes checks them under a hash
//! that is still current, and one ML-DSA-87 signature covers them all.
//!
//! # The objects
//!
//! - **Chunks** (`attestation.chunk`): every legacy object, signature
//!   objects included, as `[old identifier, sha2-384 digest]`, sorted by the
//!   old identifier's text and cut into chunks of [`CHUNK_ENTRIES`], the last
//!   one shorter. Each chunk states the format, the corpus, its number from
//!   0, and the chunk count. The same objects, corpus, author and `created`
//!   make the same chunks, byte for byte.
//! - **The index** (`attestation`): the format, the corpus, the chunk count,
//!   and each chunk's `sha2-384` identifier, in order.
//! - **A `sig`** over the index, for [`PURPOSE`], by an ML-DSA-87 key.
//!
//! # Trust
//!
//! What an attestation proves depends on who signed it, and that is the
//! reader's decision: the keys a reader trusts to attest come from the
//! reader's own configuration, never from the corpus, whose author could
//! otherwise vouch for itself. [`Attested::read`] checks the structure;
//! the caller checks the index's signature by a key it trusts.

use std::collections::BTreeMap;

use publet_core::{Cid, HashAlg, Object, ObjectError, cbor::Value};

/// The format this module reads and writes.
pub const FORMAT: &str = "attestation/1";
/// The kind of an attestation's index object.
pub const INDEX: &str = "attestation";
/// The kind of an attestation's chunk objects.
pub const CHUNK: &str = "attestation.chunk";
/// The purpose an attestation's index is signed for (Section 4.4).
pub const PURPOSE: &str = "attest";
/// How many entries a chunk holds; only the last one holds fewer. An entry
/// is about 120 bytes, so a full chunk stays near 30 KB.
pub const CHUNK_ENTRIES: usize = 256;

/// The objects an attestation is made of, before its index is signed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attestation {
    /// Each chunk's identifier and bytes, in order.
    pub chunks: Vec<(Cid, Vec<u8>)>,
    /// The index's identifier and bytes.
    pub index: (Cid, Vec<u8>),
    /// How many legacy objects it lists.
    pub entries: usize,
}

impl Attestation {
    /// Build the chunks and the index attesting every legacy object of
    /// `objects` (identifier and bytes), for the corpus `corpus`, authored by
    /// the key `author`: each named by a legacy hash, and each Ed25519
    /// signature however it is named, under the `sha2-256` identifier of its
    /// bytes, since a legacy signature counts only when it is itself
    /// attested. Other objects need no attestation.
    ///
    /// # Errors
    ///
    /// Returns [`AttestError::Mismatch`] if an object's bytes are not the
    /// ones its identifier names, and [`AttestError::Object`] if an object
    /// cannot be built.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value, sign_legacy_ed25519};
    /// use publet_graph::attest::{AttestError, Attestation};
    ///
    /// let author = Cid::of(b"a corpus key", HashAlg::DEFAULT).to_string();
    /// let claim = |content: &str| {
    ///     Object::builder("claim.prose", &author)
    ///         .created("2026-09-12T10:00:00Z")
    ///         .field("content", Value::Text(content.into()))
    ///         .build()
    /// };
    /// // Named by sha2-256, the legacy hash: it needs attesting.
    /// let old = claim("an old claim")?;
    /// let old_cid = Cid::of(&old, HashAlg::Sha2_256);
    /// // Named by sha2-384: it does not.
    /// let new = claim("a new claim")?;
    /// let new_cid = Cid::of(&new, HashAlg::Sha2_384);
    /// // An Ed25519 signature needs attesting however it is named.
    /// // A real seed comes from a random source, never a constant.
    /// let sig = Object::builder("sig", &author)
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("target", Value::Text(old_cid.to_string()))
    ///     .field("alg", Value::Text("ed25519".into()))
    ///     .field("purpose", Value::Text("authored".into()))
    ///     .field("value", Value::Bytes(sign_legacy_ed25519(&[7; 32], "authored", &old)?))
    ///     .build()?;
    /// let sig_cid = Cid::of(&sig, HashAlg::Sha2_384);
    ///
    /// let objects = [(&old_cid, old.as_slice()), (&new_cid, new.as_slice()), (&sig_cid, sig.as_slice())];
    /// let attestation = Attestation::build("demo", &author, "2026-12-15T00:00:00Z", objects)?;
    /// assert_eq!(attestation.entries, 2);
    /// assert_eq!(attestation.chunks.len(), 1);
    ///
    /// // Bytes that are not the ones their identifier names are refused.
    /// let wrong = [(&old_cid, new.as_slice())];
    /// assert!(matches!(
    ///     Attestation::build("demo", &author, "2026-12-15T00:00:00Z", wrong),
    ///     Err(AttestError::Mismatch(_))
    /// ));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn build<'a>(
        corpus: &str,
        author: &str,
        created: &str,
        objects: impl IntoIterator<Item = (&'a Cid, &'a [u8])>,
    ) -> Result<Self, AttestError> {
        let mut entries = BTreeMap::new();
        for (cid, bytes) in objects {
            if !cid.verifies(bytes) {
                return Err(AttestError::Mismatch(cid.to_string()));
            }
            if !cid.alg().is_legacy() && !legacy_signature(bytes) {
                continue;
            }
            let old = Cid::of(bytes, HashAlg::Sha2_256);
            entries.insert(old.to_string(), HashAlg::Sha2_384.digest(bytes));
        }
        let entries: Vec<(String, Vec<u8>)> = entries.into_iter().collect();
        let listed = entries.len();
        let count = entries.len().div_ceil(CHUNK_ENTRIES);
        let mut chunks = Vec::with_capacity(count);
        for (number, part) in entries.chunks(CHUNK_ENTRIES).enumerate() {
            let rows = part
                .iter()
                .map(|(old, digest)| {
                    Value::Array(vec![Value::Text(old.clone()), Value::Bytes(digest.clone())])
                })
                .collect();
            let bytes = Object::builder(CHUNK, author)
                .created(created)
                .field("format", Value::Text(FORMAT.to_owned()))
                .field("corpus", Value::Text(corpus.to_owned()))
                .field("number", Value::Uint(number as u64))
                .field("count", Value::Uint(count as u64))
                .field("entries", Value::Array(rows))
                .build()?;
            chunks.push((Cid::of(&bytes, HashAlg::DEFAULT), bytes));
        }
        let index = Object::builder(INDEX, author)
            .created(created)
            .field("format", Value::Text(FORMAT.to_owned()))
            .field("corpus", Value::Text(corpus.to_owned()))
            .field("count", Value::Uint(count as u64))
            .field(
                "chunks",
                Value::Array(
                    chunks
                        .iter()
                        .map(|(cid, _)| Value::Text(cid.to_string()))
                        .collect(),
                ),
            )
            .build()?;
        Ok(Self {
            chunks,
            index: (Cid::of(&index, HashAlg::DEFAULT), index),
            entries: listed,
        })
    }
}

/// What an attestation covers: each legacy identifier and the `sha2-384`
/// digest of its bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Attested {
    digests: BTreeMap<String, Vec<u8>>,
}

impl Attested {
    /// Read the attestation whose index is `index`, fetching each chunk's
    /// bytes with `chunk`. The index's signature is not checked here: see
    /// the module documentation. Nor is the corpus it names a filter: what
    /// counts is who signed it, and a corpus that copies in a parent's
    /// objects is covered by the parent's attestation too. Each chunk must
    /// name the same corpus as its index.
    ///
    /// # Errors
    ///
    /// Returns an [`AttestError`] naming the first thing wrong: a chunk
    /// missing or not the bytes its identifier names, a field missing or of
    /// the wrong form, another format, a chunk naming another corpus than its
    /// index, chunks out of order or not
    /// of the fixed size, entries out of order or repeated, or an entry that
    /// is not a legacy identifier and a 48-byte digest.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::attest::{AttestError, Attestation, Attested};
    ///
    /// let author = Cid::of(b"a corpus key", HashAlg::DEFAULT).to_string();
    /// let claim = Object::builder("claim.prose", &author)
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("content", Value::Text("an old claim".into()))
    ///     .build()?;
    /// let legacy = Cid::of(&claim, HashAlg::Sha2_256);
    /// let built = Attestation::build("demo", &author, "2026-12-15T00:00:00Z", [(&legacy, claim.as_slice())])?;
    /// let index = Object::parse(&built.index.1)?.verify(&built.index.0)?.into_inner();
    /// let attested = Attested::read(&index, |cid| {
    ///     built.chunks.iter().find(|(c, _)| c == cid).map(|(_, bytes)| bytes.clone())
    /// })?;
    /// assert!(attested.covers(&legacy, &claim));
    ///
    /// // A chunk the reader does not hold.
    /// assert!(matches!(Attested::read(&index, |_| None), Err(AttestError::MissingChunk(_))));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn read(
        index: &Object,
        mut chunk: impl FnMut(&Cid) -> Option<Vec<u8>>,
    ) -> Result<Self, AttestError> {
        let corpus = index
            .body()
            .get("corpus")
            .and_then(Value::as_text)
            .ok_or_else(|| AttestError::Malformed("the index names no corpus".into()))?;
        expect_header(index, INDEX, corpus)?;
        let count = uint(index, "count")?;
        let Some(Value::Array(listed)) = index.body().get("chunks") else {
            return Err(AttestError::Malformed("the index lists no chunks".into()));
        };
        if listed.len() as u64 != count {
            return Err(AttestError::Malformed(format!(
                "the index states {count} chunks and lists {}",
                listed.len()
            )));
        }
        let mut digests = BTreeMap::new();
        let mut last: Option<String> = None;
        for (number, listed) in listed.iter().enumerate() {
            let cid: Cid = listed
                .as_text()
                .and_then(|t| t.parse().ok())
                .ok_or_else(|| AttestError::Malformed(format!("chunk {number} is not a CID")))?;
            if cid.alg().is_legacy() {
                return Err(AttestError::Malformed(format!(
                    "chunk {number} is named by {}, a legacy hash",
                    cid.alg().id()
                )));
            }
            let bytes = chunk(&cid).ok_or_else(|| AttestError::MissingChunk(cid.to_string()))?;
            let object = Object::parse(&bytes)?
                .verify(&cid)
                .map_err(|_| AttestError::Mismatch(cid.to_string()))?
                .into_inner();
            expect_header(&object, CHUNK, corpus)?;
            if uint(&object, "number")? != number as u64 || uint(&object, "count")? != count {
                return Err(AttestError::Malformed(format!(
                    "{cid} does not state itself chunk {number} of {count}"
                )));
            }
            if object.author() != index.author() {
                return Err(AttestError::Malformed(format!(
                    "{cid} is not by the index's author"
                )));
            }
            let Some(Value::Array(rows)) = object.body().get("entries") else {
                return Err(AttestError::Malformed(format!("{cid} holds no entries")));
            };
            let full = (number as u64) + 1 < count;
            if rows.is_empty()
                || rows.len() > CHUNK_ENTRIES
                || (full && rows.len() != CHUNK_ENTRIES)
            {
                return Err(AttestError::Malformed(format!(
                    "chunk {number} holds {} entries; every chunk but the last holds {CHUNK_ENTRIES}",
                    rows.len()
                )));
            }
            for row in rows {
                let (old, digest) = entry(row)?;
                if last.as_deref().is_some_and(|l| l >= old.as_str()) {
                    return Err(AttestError::Malformed(format!(
                        "{old} is out of order or repeated"
                    )));
                }
                last = Some(old.clone());
                digests.insert(old, digest);
            }
        }
        Ok(Self { digests })
    }

    /// Whether this attestation covers the object `cid` with exactly these
    /// bytes: `cid` is listed, and the `sha2-384` digest of `bytes` is the
    /// one listed for it.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::attest::{Attestation, Attested};
    ///
    /// let author = Cid::of(b"a corpus key", HashAlg::DEFAULT).to_string();
    /// let claim = Object::builder("claim.prose", &author)
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("content", Value::Text("an old claim".into()))
    ///     .build()?;
    /// let legacy = Cid::of(&claim, HashAlg::Sha2_256);
    /// let built = Attestation::build("demo", &author, "2026-12-15T00:00:00Z", [(&legacy, claim.as_slice())])?;
    /// let index = Object::parse(&built.index.1)?.verify(&built.index.0)?.into_inner();
    /// let attested = Attested::read(&index, |cid| {
    ///     built.chunks.iter().find(|(c, _)| c == cid).map(|(_, bytes)| bytes.clone())
    /// })?;
    /// assert!(attested.covers(&legacy, &claim));
    /// // Other bytes under the same identifier are not covered.
    /// assert!(!attested.covers(&legacy, b"other bytes"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn covers(&self, cid: &Cid, bytes: &[u8]) -> bool {
        self.digests
            .get(&cid.to_string())
            .is_some_and(|digest| *digest == HashAlg::Sha2_384.digest(bytes))
    }

    /// How many legacy objects this attestation covers.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::attest::{Attestation, Attested};
    ///
    /// let author = Cid::of(b"a corpus key", HashAlg::DEFAULT).to_string();
    /// let claim = Object::builder("claim.prose", &author)
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("content", Value::Text("an old claim".into()))
    ///     .build()?;
    /// let legacy = Cid::of(&claim, HashAlg::Sha2_256);
    /// let built = Attestation::build("demo", &author, "2026-12-15T00:00:00Z", [(&legacy, claim.as_slice())])?;
    /// let index = Object::parse(&built.index.1)?.verify(&built.index.0)?.into_inner();
    /// let attested = Attested::read(&index, |cid| {
    ///     built.chunks.iter().find(|(c, _)| c == cid).map(|(_, bytes)| bytes.clone())
    /// })?;
    /// assert_eq!(attested.len(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.digests.len()
    }

    /// Whether it covers none.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::attest::{Attestation, Attested};
    ///
    /// // A corpus with no legacy objects: the attestation lists nothing.
    /// let author = Cid::of(b"a corpus key", HashAlg::DEFAULT).to_string();
    /// let claim = Object::builder("claim.prose", &author)
    ///     .created("2026-09-12T10:00:00Z")
    ///     .field("content", Value::Text("a new claim".into()))
    ///     .build()?;
    /// let current = Cid::of(&claim, HashAlg::Sha2_384);
    /// let built = Attestation::build("demo", &author, "2026-12-15T00:00:00Z", [(&current, claim.as_slice())])?;
    /// assert!(built.chunks.is_empty());
    ///
    /// let index = Object::parse(&built.index.1)?.verify(&built.index.0)?.into_inner();
    /// assert!(Attested::read(&index, |_| None)?.is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.digests.is_empty()
    }

    /// Add what `other` covers. Two attestations that list one identifier
    /// with different digests cannot both be right: the identifier is then
    /// covered by neither.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg, Object, cbor::Value};
    /// use publet_graph::attest::{Attestation, Attested};
    ///
    /// let author = Cid::of(b"a corpus key", HashAlg::DEFAULT).to_string();
    /// // Attest one legacy claim, as its own corpus would.
    /// let attest = |content: &str| -> Result<(Cid, Vec<u8>, Attested), Box<dyn std::error::Error>> {
    ///     let claim = Object::builder("claim.prose", &author)
    ///         .created("2026-09-12T10:00:00Z")
    ///         .field("content", Value::Text(content.into()))
    ///         .build()?;
    ///     let legacy = Cid::of(&claim, HashAlg::Sha2_256);
    ///     let built = Attestation::build("demo", &author, "2026-12-15T00:00:00Z", [(&legacy, claim.as_slice())])?;
    ///     let index = Object::parse(&built.index.1)?.verify(&built.index.0)?.into_inner();
    ///     let attested = Attested::read(&index, |cid| {
    ///         built.chunks.iter().find(|(c, _)| c == cid).map(|(_, bytes)| bytes.clone())
    ///     })?;
    ///     Ok((legacy, claim, attested))
    /// };
    /// let (a, a_bytes, mut attested) = attest("a parent's claim")?;
    /// let (b, b_bytes, other) = attest("a child's claim")?;
    ///
    /// attested.merge(other);
    /// assert_eq!(attested.len(), 2);
    /// assert!(attested.covers(&a, &a_bytes) && attested.covers(&b, &b_bytes));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn merge(&mut self, other: Self) {
        for (old, digest) in other.digests {
            match self.digests.get(&old) {
                Some(held) if *held != digest => {
                    self.digests.insert(old, Vec::new());
                }
                Some(_) => {}
                None => {
                    self.digests.insert(old, digest);
                }
            }
        }
    }
}

/// Whether `bytes` are a `sig` object made with a legacy algorithm.
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value, sign, sign_legacy_ed25519};
/// use publet_graph::attest::legacy_signature;
///
/// let key = Cid::of(b"a signing key", HashAlg::DEFAULT).to_string();
/// let target = b"an object's bytes";
/// let sig = |alg: SigAlg, value: Vec<u8>| {
///     Object::builder("sig", &key)
///         .created("2026-09-12T10:00:00Z")
///         .field("target", Value::Text(Cid::of(target, HashAlg::DEFAULT).to_string()))
///         .field("alg", Value::Text(alg.id().into()))
///         .field("purpose", Value::Text("authored".into()))
///         .field("value", Value::Bytes(value))
///         .build()
/// };
/// // A real seed comes from a random source, never a constant.
/// let seed = [7; 32];
/// let ed25519 = sig(SigAlg::Ed25519, sign_legacy_ed25519(&seed, "authored", target)?)?;
/// let mldsa87 = sig(SigAlg::DEFAULT, sign(SigAlg::DEFAULT, &seed, "authored", target)?)?;
///
/// assert!(legacy_signature(&ed25519));
/// assert!(!legacy_signature(&mldsa87));
/// // Bytes that are not a `sig` object at all.
/// assert!(!legacy_signature(target));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn legacy_signature(bytes: &[u8]) -> bool {
    Object::parse(bytes).is_ok_and(|o| {
        let o = o.peek();
        o.kind() == "sig"
            && o.body()
                .get("alg")
                .and_then(Value::as_text)
                .and_then(publet_core::SigAlg::from_id)
                .is_some_and(publet_core::SigAlg::is_legacy)
    })
}

fn expect_header(object: &Object, kind: &str, corpus: &str) -> Result<(), AttestError> {
    if object.kind() != kind {
        return Err(AttestError::Malformed(format!(
            "a {} where an {kind} was expected",
            object.kind()
        )));
    }
    let text = |k: &str| object.body().get(k).and_then(Value::as_text);
    if text("format") != Some(FORMAT) {
        return Err(AttestError::Malformed(format!(
            "the {kind} is not {FORMAT}"
        )));
    }
    match text("corpus") {
        Some(c) if c == corpus => Ok(()),
        found => Err(AttestError::OtherCorpus {
            found: found.unwrap_or_default().to_owned(),
            expected: corpus.to_owned(),
        }),
    }
}

fn uint(object: &Object, field: &str) -> Result<u64, AttestError> {
    object
        .body()
        .get(field)
        .and_then(Value::as_uint)
        .ok_or_else(|| AttestError::Malformed(format!("the {} has no {field}", object.kind())))
}

fn entry(row: &Value) -> Result<(String, Vec<u8>), AttestError> {
    let bad = || AttestError::Malformed("an entry is not [legacy CID, 48-byte digest]".into());
    let Value::Array(pair) = row else {
        return Err(bad());
    };
    let [Value::Text(old), Value::Bytes(digest)] = pair.as_slice() else {
        return Err(bad());
    };
    let cid: Cid = old.parse().map_err(|_| bad())?;
    if !cid.alg().is_legacy() || digest.len() != 48 {
        return Err(bad());
    }
    Ok((old.clone(), digest.clone()))
}

/// Why an attestation could not be built or read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum AttestError {
    /// A chunk the index lists is not held.
    #[error("the chunk {0} is not held")]
    MissingChunk(String),
    /// Bytes are not the ones their identifier names.
    #[error("{0} does not name these bytes")]
    Mismatch(String),
    /// A chunk names another corpus than its index.
    #[error("a chunk names the corpus {found:?}, and its index {expected:?}")]
    OtherCorpus {
        /// The corpus the chunk names.
        found: String,
        /// The corpus its index names.
        expected: String,
    },
    /// Something is missing or not of the form `attestation/1` requires.
    #[error("not a valid attestation: {0}")]
    Malformed(String),
    /// An object could not be parsed or built.
    #[error(transparent)]
    Object(#[from] ObjectError),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn author() -> String {
        Cid::of(b"an author", HashAlg::Sha2_384).to_string()
    }
    const WHEN: &str = "2026-12-15T00:00:00Z";

    fn legacy(n: usize) -> Vec<(Cid, Vec<u8>)> {
        (0..n)
            .map(|i| {
                let bytes = Object::builder("claim.prose", &author())
                    .created(WHEN)
                    .field("content", Value::Text(format!("claim {i}")))
                    .build()
                    .unwrap();
                (Cid::of(&bytes, HashAlg::Sha2_256), bytes)
            })
            .collect()
    }

    fn built(objects: &[(Cid, Vec<u8>)]) -> Attestation {
        Attestation::build(
            "demo",
            &author(),
            WHEN,
            objects.iter().map(|(c, b)| (c, b.as_slice())),
        )
        .unwrap()
    }

    fn read(a: &Attestation) -> Result<Attested, AttestError> {
        let index = Object::parse(&a.index.1)
            .unwrap()
            .verify(&a.index.0)
            .unwrap()
            .into_inner();
        let held: BTreeMap<String, Vec<u8>> = a
            .chunks
            .iter()
            .map(|(c, b)| (c.to_string(), b.clone()))
            .collect();
        Attested::read(&index, |cid| held.get(&cid.to_string()).cloned())
    }

    #[test]
    fn covers_every_legacy_object_across_chunks() {
        let objects = legacy(CHUNK_ENTRIES + 3);
        let a = built(&objects);
        assert_eq!(a.chunks.len(), 2);
        let attested = read(&a).unwrap();
        assert_eq!(attested.len(), CHUNK_ENTRIES + 3);
        assert!(objects.iter().all(|(c, b)| attested.covers(c, b)));
        let (first, _) = objects.first().unwrap();
        assert!(!attested.covers(first, b"other bytes"));
    }

    #[test]
    fn is_the_same_bytes_whatever_order_the_objects_come_in() {
        let mut objects = legacy(10);
        let first = built(&objects);
        objects.reverse();
        assert_eq!(built(&objects), first);
    }

    #[test]
    fn refuses_a_missing_chunk_and_reads_any_corpus_it_names() {
        let a = built(&legacy(3));
        assert_eq!(read(&a).unwrap().len(), 3);
        let index = Object::parse(&a.index.1)
            .unwrap()
            .verify(&a.index.0)
            .unwrap()
            .into_inner();
        assert!(matches!(
            Attested::read(&index, |_| None),
            Err(AttestError::MissingChunk(_))
        ));
    }

    #[test]
    fn a_conflicting_digest_covers_nothing() {
        let objects = legacy(1);
        let mut a = read(&built(&objects)).unwrap();
        let mut b = Attested::default();
        let (cid, bytes) = objects.first().unwrap();
        b.digests.insert(cid.to_string(), vec![0; 48]);
        a.merge(b);
        assert!(!a.covers(cid, bytes));
    }
}
