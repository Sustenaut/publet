//! Whether a domain's generation records are signed by its publisher
//! (Section 14.1.1).
//!
//! A record's `author` names a key but proves nothing (Section 4.3). What
//! lets a reader hold the publisher to a record is a detached `sig` object
//! (Section 4.4), by that key, over the record's bytes, for the purpose
//! `authored`. A reader checks each record it takes in, in index order, before
//! it trusts the membership the records state.
//!
//! Records written before signing began are unsigned, so a domain's history
//! can start unsigned. [`unsigned_accepted`] is the one place that says what
//! such a record is worth.

#[cfg(test)]
use publet_core::HashAlg;
use publet_core::{Cid, Object};
use publet_graph::Graph;
use thiserror::Error;

use crate::Generation;

/// The purpose a generation record is signed for.
pub const PURPOSE: &str = "authored";

/// What a record's signatures show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordSignature {
    /// A signature by the record's author verifies.
    Signed,
    /// No signature targets the record.
    Unsigned,
    /// Signatures target the record, and none by its author verifies: a
    /// wrong key, or bytes that were changed.
    Forged,
}

/// Why a domain's records are refused.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum SignatureError {
    /// A signature targets the record and does not verify by its author.
    #[error(
        "generation {index} ({cid}) carries a signature that does not verify by its author: \
         a wrong key, or changed bytes"
    )]
    Forged {
        /// The record's index.
        index: u64,
        /// The record.
        cid: String,
    },
    /// The record is unsigned, after an earlier record of the domain was signed.
    #[error(
        "generation {index} ({cid}) is unsigned, after an earlier generation of this domain \
         was signed"
    )]
    UnsignedAfterSigned {
        /// The record's index.
        index: u64,
        /// The record.
        cid: String,
    },
    /// The record is signed by a key that does not continue the one that
    /// signed the domain's earlier records.
    #[error(
        "generation {index} ({cid}) is signed by {found}, which does not continue {expected}, \
         the key that signed the earlier generations"
    )]
    PublisherChanged {
        /// The record's index.
        index: u64,
        /// The record.
        cid: String,
        /// The key that signed before.
        expected: String,
        /// The key that signed this one.
        found: String,
    },
    /// The first signed record is by a key that does not continue the author
    /// of the domain's manifest.
    #[error(
        "generation {index} ({cid}) is signed by {found}, which does not continue {publisher}, \
         the author of the domain's manifest"
    )]
    NotThePublisher {
        /// The record's index.
        index: u64,
        /// The record.
        cid: String,
        /// The author of the manifest.
        publisher: String,
        /// The key that signed the record.
        found: String,
    },
    /// The record is after those the manifest covers, and no signature covers
    /// it.
    #[error(
        "generation {index} ({cid}) is after those the domain's manifest covers, and {publisher}, \
         its author, signed neither it nor a later one"
    )]
    NotVouchedFor {
        /// The record's index.
        index: u64,
        /// The record.
        cid: String,
        /// The author of the manifest.
        publisher: String,
    },
}

/// Whether an unsigned record is accepted, given whether an earlier record of
/// its domain was signed. Records from before signing began stay readable. A
/// signature that stops is refused, since dropping it is what a forger would
/// do. To refuse every unsigned record instead, return `false` here.
///
/// # Examples
///
/// ```
/// use publet_domain::unsigned_accepted;
///
/// assert!(unsigned_accepted(false));
/// assert!(!unsigned_accepted(true));
/// ```
#[must_use]
pub fn unsigned_accepted(signed_before: bool) -> bool {
    !signed_before
}

/// What the signatures in `graph` show about `record`.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value, sign, verifying_key};
/// use publet_domain::{PURPOSE, RecordSignature, record_signature, signature_graph};
///
/// // An object of `kind` by `author`: its identifier and its bytes.
/// fn build(kind: &str, author: &Cid, fields: &[(&str, Value)]) -> Result<(Cid, Vec<u8>), publet_core::ObjectError> {
///     let mut builder = Object::builder(kind, &author.to_string()).created("2026-10-05T00:00:00Z");
///     for (name, value) in fields {
///         builder = builder.field(name, value.clone());
///     }
///     let bytes = builder.build()?;
///     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
/// }
/// let text = |text: &str| Value::Text(text.to_owned());
///
/// // A real seed comes from a random source, never a constant.
/// let seed = [7u8; 32];
/// let public = verifying_key(SigAlg::DEFAULT, &seed)?;
/// let key = build("key", &Cid::of(&public, HashAlg::DEFAULT), &[
///     ("alg", text(SigAlg::DEFAULT.id())),
///     ("pubkey", Value::Bytes(public.clone())),
///     ("principal", text("organization")),
/// ])?;
/// let domain = Cid::of(b"the domain's manifest", HashAlg::Sha2_256);
/// let record = |index: u64| build("generation", &key.0, &[
///     ("domain", text(&domain.to_string())),
///     ("index", Value::Uint(index)),
/// ]);
/// let signature = |of: &(Cid, Vec<u8>)| -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
///     Ok(build("sig", &key.0, &[
///         ("target", text(&of.0.to_string())),
///         ("alg", text(SigAlg::DEFAULT.id())),
///         ("value", Value::Bytes(sign(SigAlg::DEFAULT, &seed, PURPOSE, &of.1)?)),
///         ("purpose", text(PURPOSE)),
///     ])?)
/// };
///
/// let (signed, unsigned) = (record(0)?, record(1)?);
/// let graph = signature_graph(&[key.clone(), signed.clone(), signature(&signed)?, unsigned.clone()]);
/// assert_eq!(record_signature(&graph, &signed.0), RecordSignature::Signed);
/// assert_eq!(record_signature(&graph, &unsigned.0), RecordSignature::Unsigned);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn record_signature(graph: &Graph, record: &Cid) -> RecordSignature {
    let Some(object) = graph.object(record) else {
        return RecordSignature::Unsigned;
    };
    if graph.is_signed_by(object.author(), record, PURPOSE) {
        RecordSignature::Signed
    } else if graph.signatures_of(record).is_empty() {
        RecordSignature::Unsigned
    } else {
        RecordSignature::Forged
    }
}

/// Check the signatures of a domain's records, given in index order from its
/// genesis or from where the reader is. Returns a warning for each unsigned
/// record accepted.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value, sign, verifying_key};
/// use publet_domain::{PURPOSE, SignatureError, check_records, signature_graph};
///
/// // An object of `kind` by `author`: its identifier and its bytes.
/// fn build(kind: &str, author: &Cid, fields: &[(&str, Value)]) -> Result<(Cid, Vec<u8>), publet_core::ObjectError> {
///     let mut builder = Object::builder(kind, &author.to_string()).created("2026-10-05T00:00:00Z");
///     for (name, value) in fields {
///         builder = builder.field(name, value.clone());
///     }
///     let bytes = builder.build()?;
///     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
/// }
/// let text = |text: &str| Value::Text(text.to_owned());
///
/// // A real seed comes from a random source, never a constant.
/// let seed = [7u8; 32];
/// let public = verifying_key(SigAlg::DEFAULT, &seed)?;
/// let key = build("key", &Cid::of(&public, HashAlg::DEFAULT), &[
///     ("alg", text(SigAlg::DEFAULT.id())),
///     ("pubkey", Value::Bytes(public.clone())),
///     ("principal", text("organization")),
/// ])?;
/// let domain = Cid::of(b"the domain's manifest", HashAlg::Sha2_256);
/// let record = |index: u64| build("generation", &key.0, &[
///     ("domain", text(&domain.to_string())),
///     ("index", Value::Uint(index)),
/// ]);
/// let signature = |of: &(Cid, Vec<u8>)| -> Result<(Cid, Vec<u8>), Box<dyn std::error::Error>> {
///     Ok(build("sig", &key.0, &[
///         ("target", text(&of.0.to_string())),
///         ("alg", text(SigAlg::DEFAULT.id())),
///         ("value", Value::Bytes(sign(SigAlg::DEFAULT, &seed, PURPOSE, &of.1)?)),
///         ("purpose", text(PURPOSE)),
///     ])?)
/// };
///
/// let (one, two) = (record(0)?, record(1)?);
/// let chain = [one.0.clone(), two.0.clone()];
///
/// // Records from before the publisher signed are accepted, with a warning.
/// let graph = signature_graph(&[key.clone(), one.clone(), two.clone(), signature(&two)?]);
/// assert_eq!(check_records(&graph, &chain)?.len(), 1);
///
/// // A signature that stops is refused.
/// let graph = signature_graph(&[key.clone(), one.clone(), two.clone(), signature(&one)?]);
/// let refused = check_records(&graph, &chain);
/// assert!(matches!(refused, Err(SignatureError::UnsignedAfterSigned { index: 1, .. })));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`SignatureError`] for the first record whose signature is forged,
/// that is unsigned where [`unsigned_accepted`] refuses it, or that is signed
/// by a key that does not continue the earlier records' signer (Section 10.5).
pub fn check_records(graph: &Graph, chain: &[Cid]) -> Result<Vec<String>, SignatureError> {
    let mut publisher: Option<Cid> = None;
    let mut warnings = Vec::new();
    for cid in chain {
        let object = graph.object(cid);
        let index = object
            .and_then(|o| o.body().get("index"))
            .and_then(publet_core::cbor::Value::as_uint)
            .unwrap_or_default();
        let text = cid.to_string();
        match record_signature(graph, cid) {
            RecordSignature::Signed => {
                let Some(author) = object.map(Object::author) else {
                    continue;
                };
                if let Some(expected) = &publisher
                    && !graph.continues_key(expected, author)
                {
                    return Err(SignatureError::PublisherChanged {
                        index,
                        cid: text,
                        expected: expected.to_string(),
                        found: author.to_string(),
                    });
                }
                publisher = Some(author.clone());
            }
            RecordSignature::Forged => return Err(SignatureError::Forged { index, cid: text }),
            RecordSignature::Unsigned if unsigned_accepted(publisher.is_some()) => {
                warnings.push(format!(
                    "generation {index} ({text}) is unsigned; accepted, as no earlier generation \
                     of this domain is signed"
                ));
            }
            RecordSignature::Unsigned => {
                return Err(SignatureError::UnsignedAfterSigned { index, cid: text });
            }
        }
    }
    Ok(warnings)
}

/// Check that a domain's publisher vouches for every one of its records, given
/// from the genesis on, in index order, after [`crate::replay`] and
/// [`check_records`] accepted them.
///
/// The publisher is `author`, the author of the domain's manifest. The domain's
/// identifier commits to the manifest and so to `snapshot`, the membership the
/// manifest names: the records up to that one need no signature. A later one
/// needs the publisher's, on itself or on a record after it, since each record
/// names the one before it.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, SigAlg, cbor::Value, sign, verifying_key};
/// use publet_domain::{Generation, PURPOSE, SignatureError, check_publisher, signature_graph};
///
/// // An object of `kind` by `author`: its identifier and its bytes.
/// fn build(kind: &str, author: &Cid, fields: &[(&str, Value)]) -> Result<(Cid, Vec<u8>), publet_core::ObjectError> {
///     let mut builder = Object::builder(kind, &author.to_string()).created("2026-10-05T00:00:00Z");
///     for (name, value) in fields {
///         builder = builder.field(name, value.clone());
///     }
///     let bytes = builder.build()?;
///     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
/// }
/// let text = |text: &str| Value::Text(text.to_owned());
///
/// // A real seed comes from a random source, never a constant.
/// let seed = [7u8; 32];
/// let public = verifying_key(SigAlg::DEFAULT, &seed)?;
/// let key = build("key", &Cid::of(&public, HashAlg::DEFAULT), &[
///     ("alg", text(SigAlg::DEFAULT.id())),
///     ("pubkey", Value::Bytes(public.clone())),
///     ("principal", text("organization")),
/// ])?;
///
/// // The manifest, by the same key, names the root after the first record.
/// let domain = Cid::of(b"the domain's manifest", HashAlg::Sha2_256);
/// let first_root = Cid::of(b"the first membership root", HashAlg::Sha2_256);
/// let next_root = Cid::of(b"the next membership root", HashAlg::Sha2_256);
/// let one = build("generation", &key.0, &[
///     ("domain", text(&domain.to_string())),
///     ("index", Value::Uint(0)),
///     ("snapshot", text(&first_root.to_string())),
/// ])?;
/// let two = build("generation", &key.0, &[
///     ("domain", text(&domain.to_string())),
///     ("index", Value::Uint(1)),
///     ("parent", text(&one.0.to_string())),
///     ("snapshot", text(&next_root.to_string())),
/// ])?;
/// let mut records = Vec::new();
/// for (cid, bytes) in [&one, &two] {
///     records.push((cid.clone(), Generation::from_object(Object::parse(bytes)?.peek())?));
/// }
///
/// // Nobody signed the second record, which the manifest does not cover.
/// let graph = signature_graph(&[key.clone(), one.clone(), two.clone()]);
/// let refused = check_publisher(&graph, &key.0, &first_root, &records);
/// assert!(matches!(refused, Err(SignatureError::NotVouchedFor { index: 1, .. })));
///
/// // The publisher's signature on it covers the first record too.
/// let signature = build("sig", &key.0, &[
///     ("target", text(&two.0.to_string())),
///     ("alg", text(SigAlg::DEFAULT.id())),
///     ("value", Value::Bytes(sign(SigAlg::DEFAULT, &seed, PURPOSE, &two.1)?)),
///     ("purpose", text(PURPOSE)),
/// ])?;
/// let graph = signature_graph(&[key.clone(), one, two, signature]);
/// assert_eq!(check_publisher(&graph, &key.0, &first_root, &records), Ok(()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`SignatureError::NotThePublisher`] when the first signed record is
/// signed by a key that does not continue `author` (Section 10.5), and
/// [`SignatureError::NotVouchedFor`] for the first record after `snapshot` when
/// no record is signed.
pub fn check_publisher(
    graph: &Graph,
    author: &Cid,
    snapshot: &Cid,
    records: &[(Cid, Generation)],
) -> Result<(), SignatureError> {
    let signed = records
        .iter()
        .find(|(cid, _)| record_signature(graph, cid) == RecordSignature::Signed);
    if let Some((cid, record)) = signed {
        // `check_records` accepts no unsigned record after this one, and no
        // key that does not continue this one's.
        return match graph.object(cid).map(Object::author) {
            Some(found) if !graph.continues_key(author, found) => {
                Err(SignatureError::NotThePublisher {
                    index: record.index,
                    cid: cid.to_string(),
                    publisher: author.to_string(),
                    found: found.to_string(),
                })
            }
            _ => Ok(()),
        };
    }
    let covered = records
        .iter()
        .position(|(_, record)| record.snapshot == *snapshot)
        .map_or(0, |at| at.saturating_add(1));
    match records.get(covered) {
        Some((cid, record)) => Err(SignatureError::NotVouchedFor {
            index: record.index,
            cid: cid.to_string(),
            publisher: author.to_string(),
        }),
        None => Ok(()),
    }
}

/// The graph [`check_records`] needs: the generation records, signatures,
/// keys and key links ([`publet_graph::KEY_LINK`]) among `objects`, which may
/// hold anything else too. An object that
/// cannot be read is left out.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, cbor::Value};
/// use publet_domain::signature_graph;
///
/// let author = Cid::of(b"the publisher's key object", HashAlg::Sha2_256).to_string();
/// let record = Object::builder("generation", &author)
///     .created("2026-10-05T00:00:00Z")
///     .field("index", Value::Uint(0))
///     .build()?;
/// let named = |bytes: &[u8]| (Cid::of(bytes, HashAlg::Sha2_256), bytes.to_vec());
/// let (record, noise) = (named(&record), named(b"not an object"));
///
/// let graph = signature_graph(&[record.clone(), noise.clone()]);
/// assert!(graph.object(&record.0).is_some());
/// assert!(graph.object(&noise.0).is_none());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn signature_graph(objects: &[(Cid, Vec<u8>)]) -> Graph {
    let relevant = objects
        .iter()
        .filter(|(cid, bytes)| {
            cid.verifies(bytes)
                && Object::parse(bytes).is_ok_and(|o| {
                    matches!(o.peek().kind(), "generation" | "sig" | "key")
                        || o.peek().kind() == publet_graph::KEY_LINK
                })
        })
        .cloned();
    publet_graph::load::from_objects_quietly(relevant).unwrap_or_default()
}

/// The records among `objects` that belong to `domain`, in index order.
///
/// # Examples
///
/// ```
/// use publet_core::{Cid, HashAlg, Object, ObjectError, cbor::Value};
/// use publet_domain::records_of;
///
/// let name = |text: &str| Cid::of(text.as_bytes(), HashAlg::Sha2_256);
/// let record = |domain: &str, index: u64| -> Result<(Cid, Vec<u8>), ObjectError> {
///     let bytes = Object::builder("generation", &name("the publisher's key").to_string())
///         .created("2026-10-05T00:00:00Z")
///         .field("domain", Value::Text(name(domain).to_string()))
///         .field("index", Value::Uint(index))
///         .build()?;
///     Ok((Cid::of(&bytes, HashAlg::Sha2_256), bytes))
/// };
/// let (first, second) = (record("tides", 0)?, record("tides", 1)?);
/// let held = [second.clone(), record("winds", 0)?, first.clone()];
/// assert_eq!(records_of(&held, &name("tides")), [first.0, second.0]);
/// # Ok::<(), ObjectError>(())
/// ```
#[must_use]
pub fn records_of(objects: &[(Cid, Vec<u8>)], domain: &Cid) -> Vec<Cid> {
    let mut records: Vec<(u64, Cid)> = objects
        .iter()
        .filter_map(|(cid, bytes)| {
            let parsed = Object::parse(bytes).ok()?;
            let object = parsed.peek();
            let body = object.body();
            (object.kind() == "generation"
                && body
                    .get("domain")
                    .and_then(publet_core::cbor::Value::as_text)
                    == Some(domain.to_string().as_str()))
            .then(|| {
                (
                    body.get("index")
                        .and_then(publet_core::cbor::Value::as_uint)
                        .unwrap_or_default(),
                    cid.clone(),
                )
            })
        })
        .collect();
    records.sort_by_key(|(index, cid)| (*index, cid.to_string()));
    records.dedup_by(|a, b| a.1 == b.1);
    records.into_iter().map(|(_, cid)| cid).collect()
}

#[cfg(test)]
mod tests {
    use publet_core::{SigAlg, cbor::Value};

    use super::*;

    const CREATED: &str = "2026-11-03T00:00:00Z";

    struct Key {
        seed: [u8; 32],
        cid: Cid,
        bytes: Vec<u8>,
    }

    fn key(n: u8) -> Key {
        let seed = [n; 32];
        let public = publet_core::verifying_key(SigAlg::Ed25519, &seed).unwrap();
        let bytes = Object::builder("key", &Cid::of(&public, HashAlg::Sha2_256).to_string())
            .created(CREATED)
            .field("alg", Value::Text("ed25519".into()))
            .field("pubkey", Value::Bytes(public))
            .field("principal", Value::Text("human".into()))
            .build()
            .unwrap();
        Key {
            seed,
            cid: Cid::of(&bytes, HashAlg::Sha2_256),
            bytes,
        }
    }

    fn record(author: &Key, index: u64) -> (Cid, Vec<u8>) {
        let bytes = Object::builder("generation", &author.cid.to_string())
            .created(CREATED)
            .field(
                "domain",
                Value::Text(Cid::of(b"d", HashAlg::Sha2_256).to_string()),
            )
            .field("index", Value::Uint(index))
            .build()
            .unwrap();
        (Cid::of(&bytes, HashAlg::Sha2_256), bytes)
    }

    fn sign(by: &Key, target: &(Cid, Vec<u8>), message: Option<&[u8]>) -> (Cid, Vec<u8>) {
        let value =
            publet_core::sign_legacy_ed25519(&by.seed, PURPOSE, message.unwrap_or(&target.1))
                .unwrap();
        let bytes = Object::builder("sig", &by.cid.to_string())
            .created(CREATED)
            .field("target", Value::Text(target.0.to_string()))
            .field("alg", Value::Text("ed25519".into()))
            .field("value", Value::Bytes(value))
            .field("purpose", Value::Text(PURPOSE.into()))
            .build()
            .unwrap();
        (Cid::of(&bytes, HashAlg::Sha2_256), bytes)
    }

    fn check(
        objects: &[(Cid, Vec<u8>)],
        chain: &[&(Cid, Vec<u8>)],
    ) -> Result<Vec<String>, SignatureError> {
        let graph = signature_graph(objects);
        let chain: Vec<Cid> = chain.iter().map(|(c, _)| c.clone()).collect();
        check_records(&graph, &chain)
    }

    // covers: check_records, record_signature, signature_graph
    #[test]
    fn signed_records_pass_and_unsigned_ones_before_them_are_only_warned_about() {
        let k = key(1);
        let (one, two) = (record(&k, 1), record(&k, 2));
        let signed = vec![
            (k.cid.clone(), k.bytes.clone()),
            one.clone(),
            two.clone(),
            sign(&k, &one, None),
            sign(&k, &two, None),
        ];
        assert_eq!(check(&signed, &[&one, &two]).unwrap(), Vec::<String>::new());

        let late = vec![
            (k.cid.clone(), k.bytes.clone()),
            one.clone(),
            two.clone(),
            sign(&k, &two, None),
        ];
        assert_eq!(check(&late, &[&one, &two]).unwrap().len(), 1);
    }

    // covers: check_records, unsigned_accepted
    #[test]
    fn an_unsigned_record_after_a_signed_one_is_refused() {
        let k = key(1);
        let (one, two) = (record(&k, 1), record(&k, 2));
        let objects = vec![
            (k.cid.clone(), k.bytes.clone()),
            one.clone(),
            two.clone(),
            sign(&k, &one, None),
        ];
        assert!(matches!(
            check(&objects, &[&one, &two]),
            Err(SignatureError::UnsignedAfterSigned { index: 2, .. })
        ));
        assert!(unsigned_accepted(false) && !unsigned_accepted(true));
    }

    // covers: check_records, record_signature
    #[test]
    fn a_signature_by_another_key_or_over_other_bytes_is_forged() {
        let (k, other) = (key(1), key(2));
        let one = record(&k, 1);
        let keys = vec![
            (k.cid.clone(), k.bytes.clone()),
            (other.cid.clone(), other.bytes.clone()),
        ];
        let mut wrong_key = keys.clone();
        wrong_key.extend([one.clone(), sign(&other, &one, None)]);
        assert!(matches!(
            check(&wrong_key, &[&one]),
            Err(SignatureError::Forged { .. })
        ));
        let mut tampered = keys;
        tampered.extend([one.clone(), sign(&k, &one, Some(b"other bytes"))]);
        assert!(matches!(
            check(&tampered, &[&one]),
            Err(SignatureError::Forged { .. })
        ));
    }

    // covers: check_records
    #[test]
    fn a_record_signed_by_a_key_that_does_not_continue_the_publisher_is_refused() {
        let (k, other) = (key(1), key(2));
        let (one, two) = (record(&k, 1), record(&other, 2));
        let objects = vec![
            (k.cid.clone(), k.bytes.clone()),
            (other.cid.clone(), other.bytes.clone()),
            one.clone(),
            two.clone(),
            sign(&k, &one, None),
            sign(&other, &two, None),
        ];
        assert!(matches!(
            check(&objects, &[&one, &two]),
            Err(SignatureError::PublisherChanged { index: 2, .. })
        ));
    }

    /// A domain's first `count` records by `k`, each with its own snapshot.
    fn history(k: &Key, count: u64) -> Vec<(Cid, Vec<u8>)> {
        let domain = Cid::of(b"the domain's manifest", HashAlg::Sha2_256);
        let mut records: Vec<(Cid, Vec<u8>)> = Vec::new();
        for index in 0..count {
            let mut builder = Object::builder("generation", &k.cid.to_string())
                .created(CREATED)
                .field("domain", Value::Text(domain.to_string()))
                .field("index", Value::Uint(index))
                .field("snapshot", Value::Text(root(index).to_string()));
            if let Some((parent, _)) = records.last() {
                builder = builder.field("parent", Value::Text(parent.to_string()));
            }
            let record = builder.build().unwrap();
            records.push((Cid::of(&record, HashAlg::Sha2_256), record));
        }
        records
    }

    /// What `records` state.
    fn stated(records: &[(Cid, Vec<u8>)]) -> Vec<(Cid, Generation)> {
        records
            .iter()
            .map(|(cid, bytes)| {
                let object = Object::parse(bytes).unwrap();
                let record = Generation::from_object(object.peek()).unwrap();
                (cid.clone(), record)
            })
            .collect()
    }

    fn root(index: u64) -> Cid {
        Cid::of(&index.to_be_bytes(), HashAlg::Sha2_256)
    }

    // covers: check_publisher
    #[test]
    fn records_after_the_manifest_need_the_publisher_s_signature_on_them_or_later() {
        let k = key(1);
        let bytes = history(&k, 4);
        let (records, three) = (stated(&bytes), stated(&history(&k, 3)));
        let mut objects = vec![(k.cid.clone(), k.bytes.clone())];
        objects.extend(bytes.clone());
        let unsigned = signature_graph(&objects);
        // A manifest that names the root after the third record covers three.
        assert_eq!(check_publisher(&unsigned, &k.cid, &root(2), &three), Ok(()));
        assert!(matches!(
            check_publisher(&unsigned, &k.cid, &root(2), &records),
            Err(SignatureError::NotVouchedFor { index: 3, .. })
        ));
        // A root that no record gives covers none of them.
        assert!(matches!(
            check_publisher(&unsigned, &k.cid, &root(9), &records),
            Err(SignatureError::NotVouchedFor { index: 0, .. })
        ));

        objects.push(sign(&k, bytes.last().unwrap(), None));
        let signed = signature_graph(&objects);
        assert_eq!(check_publisher(&signed, &k.cid, &root(0), &records), Ok(()));
        // Without the record that is signed, those before it are not covered.
        assert!(matches!(
            check_publisher(&signed, &k.cid, &root(0), &three),
            Err(SignatureError::NotVouchedFor { index: 1, .. })
        ));
        assert_eq!(check_publisher(&signed, &k.cid, &root(0), &[]), Ok(()));
    }

    // covers: check_publisher
    #[test]
    fn a_first_signature_by_another_key_than_the_manifest_s_author_is_refused() {
        let (k, other) = (key(1), key(2));
        let bytes = history(&other, 2);
        let records = stated(&bytes);
        let mut objects = vec![
            (k.cid.clone(), k.bytes.clone()),
            (other.cid.clone(), other.bytes.clone()),
            sign(&other, bytes.last().unwrap(), None),
        ];
        objects.extend(bytes);
        let graph = signature_graph(&objects);
        let refused = check_publisher(&graph, &k.cid, &root(1), &records);
        assert!(matches!(
            refused,
            Err(SignatureError::NotThePublisher { index: 1, publisher, found, .. })
                if publisher == k.cid.to_string() && found == other.cid.to_string()
        ));
    }
}
