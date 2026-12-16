//! Content identifiers (R2, Section 4.2).
//!
//! R2 requires every object to be named by the hash of its canonical
//! serialization, and retrieved bytes to be verified against the name they
//! were asked for. [`Cid::of`] does the naming; [`Cid::verifies`] and
//! `Object::verify` do the checking, and nothing downstream accepts bytes
//! that have not been through one of them.
//!
//! A CID names an object by the hash of its canonical serialization:
//!
//! ```text
//! pub:<hash-algorithm-id>:<base32-lower-no-pad(digest)>
//! ```
//!
//! The algorithm identifier travels in-band so that a future migration is a
//! new identifier rather than a flag day (Section 15).
//!
//! # Examples
//!
//! ```
//! use publet_core::{cbor, Cid, HashAlg};
//!
//! let bytes = cbor::encode(&cbor::Value::Text("hello".into()));
//! let cid = Cid::of(&bytes, HashAlg::Sha2_256);
//! assert!(cid.to_string().starts_with("pub:sha2-256:"));
//! assert!(cid.verifies(&bytes));
//! ```

use std::fmt;
use std::str::FromStr;

use sha2::{Digest as _, Sha256, Sha384};
use thiserror::Error;

/// A hash algorithm usable for content identifiers.
///
/// `sha2-384` names every new object ([`HashAlg::DEFAULT`]). `sha2-256` is
/// legacy: every implementation still reads it (Section 4.2), and objects
/// already named by it keep their names, but nothing new is named by it.
/// Further algorithms are added as
/// variants rather than as a trait object, because the set is small, closed
/// at any given protocol version, and exhaustively matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum HashAlg {
    /// SHA-256: legacy, read but not used for new objects.
    Sha2_256,
    /// SHA-384 (FIPS 180-4), the identifier of new objects.
    Sha2_384,
}

impl HashAlg {
    /// The algorithm that names new objects: SHA-384.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    ///
    /// let cid = Cid::of(b"", HashAlg::DEFAULT);
    /// assert!(cid.to_string().starts_with("pub:sha2-384:"));
    /// assert!(HashAlg::Sha2_256.is_legacy());
    /// ```
    pub const DEFAULT: HashAlg = HashAlg::Sha2_384;

    /// Whether this algorithm is legacy: its identifiers are read and
    /// verified, and no new object is named by it.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::HashAlg;
    ///
    /// assert!(HashAlg::Sha2_256.is_legacy());
    /// assert!(!HashAlg::Sha2_384.is_legacy());
    /// ```
    #[must_use]
    pub fn is_legacy(self) -> bool {
        matches!(self, Self::Sha2_256)
    }

    /// The in-band identifier used in a CID.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::HashAlg;
    ///
    /// assert_eq!(HashAlg::Sha2_256.id(), "sha2-256");
    /// ```
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Sha2_256 => "sha2-256",
            Self::Sha2_384 => "sha2-384",
        }
    }

    /// Resolve an in-band identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::HashAlg;
    ///
    /// assert_eq!(HashAlg::from_id("sha2-256"), Some(HashAlg::Sha2_256));
    /// // An algorithm this implementation does not know.
    /// assert_eq!(HashAlg::from_id("md5"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "sha2-256" => Some(Self::Sha2_256),
            "sha2-384" => Some(Self::Sha2_384),
            _ => None,
        }
    }

    /// Hash `bytes` with this algorithm.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::HashAlg;
    ///
    /// // SHA-256 of the empty string.
    /// let digest = HashAlg::Sha2_256.digest(b"");
    /// assert_eq!(digest.len(), 32);
    /// assert_eq!(digest[..4], [0xe3, 0xb0, 0xc4, 0x42]);
    /// ```
    #[must_use]
    pub fn digest(self, bytes: &[u8]) -> Vec<u8> {
        match self {
            Self::Sha2_256 => Sha256::digest(bytes).to_vec(),
            Self::Sha2_384 => Sha384::digest(bytes).to_vec(),
        }
    }
}

/// A content identifier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Cid {
    alg: HashAlg,
    digest: Vec<u8>,
}

impl Cid {
    /// Compute the identifier of `bytes` under `alg`.
    ///
    /// `bytes` must already be canonical; this does not check that, because
    /// callers holding a decoded object have checked it already and callers
    /// holding raw input should use [`crate::cbor::decode`] first.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    ///
    /// let cid = Cid::of(b"", HashAlg::Sha2_256);
    /// assert_eq!(
    ///     cid.to_string(),
    ///     "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpemsnzgtfeswmrw6csxbkq",
    /// );
    /// // The same bytes always have the same identifier.
    /// assert_eq!(Cid::of(b"", HashAlg::Sha2_256), cid);
    /// ```
    #[must_use]
    pub fn of(bytes: &[u8], alg: HashAlg) -> Self {
        Self {
            alg,
            digest: alg.digest(bytes),
        }
    }

    /// Construct from a digest computed elsewhere.
    ///
    /// Merkle roots are digests rather than hashes of any single byte
    /// string, so they cannot be produced by [`Cid::of`]. Returns `None`
    /// when the digest length does not match the algorithm.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    ///
    /// let digest = HashAlg::Sha2_256.digest(b"");
    /// let cid = Cid::from_digest(HashAlg::Sha2_256, &digest).unwrap();
    /// assert_eq!(cid, Cid::of(b"", HashAlg::Sha2_256));
    ///
    /// // A digest of the wrong length for the algorithm is refused.
    /// assert_eq!(Cid::from_digest(HashAlg::Sha2_256, &digest[..31]), None);
    /// ```
    #[must_use]
    pub fn from_digest(alg: HashAlg, digest: &[u8]) -> Option<Self> {
        if digest.len() != alg.digest(&[]).len() {
            return None;
        }
        Some(Self {
            alg,
            digest: digest.to_vec(),
        })
    }

    /// The algorithm this identifier uses.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    ///
    /// let cid: Cid = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpemsnzgtfeswmrw6csxbkq".parse()?;
    /// assert_eq!(cid.alg(), HashAlg::Sha2_256);
    /// # Ok::<(), publet_core::CidError>(())
    /// ```
    #[must_use]
    pub fn alg(&self) -> HashAlg {
        self.alg
    }

    /// The raw digest.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    ///
    /// let cid = Cid::of(b"", HashAlg::Sha2_256);
    /// assert_eq!(cid.digest(), HashAlg::Sha2_256.digest(b"").as_slice());
    /// ```
    #[must_use]
    pub fn digest(&self) -> &[u8] {
        &self.digest
    }

    /// Whether `bytes` hash to this identifier.
    ///
    /// Section 4.2 requires a recipient to verify retrieved bytes against
    /// the identifier they asked for before parsing them.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::{Cid, HashAlg};
    ///
    /// let cid = Cid::of(b"the bytes asked for", HashAlg::Sha2_256);
    /// assert!(cid.verifies(b"the bytes asked for"));
    /// // Bytes a peer substituted do not match the identifier asked for.
    /// assert!(!cid.verifies(b"other bytes"));
    /// ```
    #[must_use]
    pub fn verifies(&self, bytes: &[u8]) -> bool {
        self.alg.digest(bytes) == self.digest
    }
}

impl fmt::Display for Cid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "pub:{}:{}", self.alg.id(), base32_lower(&self.digest))
    }
}

/// Reasons a string is not a well-formed CID.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum CidError {
    /// The `pub:` scheme prefix was absent.
    #[error("not a CID: expected a `pub:` prefix")]
    MissingScheme,
    /// The three-part structure was not present.
    #[error("not a CID: expected pub:<algorithm>:<digest>")]
    Malformed,
    /// The algorithm identifier is not implemented.
    #[error("unknown hash algorithm: {0}")]
    UnknownAlgorithm(String),
    /// The digest was not lower-case unpadded base32.
    #[error("invalid digest encoding: {0}")]
    InvalidDigest(&'static str),
    /// The digest length did not match the algorithm.
    #[error("digest length {got} does not match {alg} (expected {expected})")]
    WrongDigestLength {
        /// The algorithm named in the identifier.
        alg: &'static str,
        /// Expected digest length in bytes.
        expected: usize,
        /// Length actually decoded.
        got: usize,
    },
}

impl FromStr for Cid {
    type Err = CidError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rest = s.strip_prefix("pub:").ok_or(CidError::MissingScheme)?;
        let (alg_id, digest_text) = rest.split_once(':').ok_or(CidError::Malformed)?;
        if alg_id.is_empty() || digest_text.is_empty() {
            return Err(CidError::Malformed);
        }
        let alg = HashAlg::from_id(alg_id)
            .ok_or_else(|| CidError::UnknownAlgorithm(alg_id.to_owned()))?;
        let digest = base32_lower_decode(digest_text)?;
        let expected = alg.digest(&[]).len();
        if digest.len() != expected {
            return Err(CidError::WrongDigestLength {
                alg: alg.id(),
                expected,
                got: digest.len(),
            });
        }
        Ok(Self { alg, digest })
    }
}

const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";

/// RFC 4648 base32, lower case, no padding.
///
/// Every index below is masked to five bits and the alphabet has exactly 32
/// entries, so the lookups cannot be out of range. A fallback character
/// would silently corrupt a digest, which is worse than an annotated index.
#[allow(clippy::indexing_slicing)]
fn base32_lower(data: &[u8]) -> String {
    let mut out = String::with_capacity(data.len().div_ceil(5) * 8);
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for &byte in data {
        acc = (acc << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            let index = ((acc >> bits) & 0x1f) as usize;
            out.push(char::from(ALPHABET[index]));
        }
    }
    if bits > 0 {
        let index = ((acc << (5 - bits)) & 0x1f) as usize;
        out.push(char::from(ALPHABET[index]));
    }
    out
}

fn base32_lower_decode(text: &str) -> Result<Vec<u8>, CidError> {
    let mut out = Vec::with_capacity(text.len().div_ceil(8) * 5);
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    for ch in text.chars() {
        let value = match ch {
            'a'..='z' => u32::from(ch as u8 - b'a'),
            '2'..='7' => u32::from(ch as u8 - b'2') + 26,
            'A'..='Z' => {
                return Err(CidError::InvalidDigest("digests are lower case"));
            }
            '=' => return Err(CidError::InvalidDigest("digests are unpadded")),
            _ => return Err(CidError::InvalidDigest("not a base32 character")),
        };
        acc = (acc << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            // Masking to 8 bits makes the narrowing exact.
            #[allow(clippy::cast_possible_truncation)]
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    // Five or more bits left over is a whole character the digest does not
    // need: with SHA-384's 48 bytes, a 78th character of zeros would still
    // decode to the same 48. The shortest text is the only one.
    if bits >= 5 {
        return Err(CidError::InvalidDigest(
            "a character after the digest; an identifier has one text form",
        ));
    }
    // The bits left after the last whole byte are padding, and RFC 4648
    // encoders write them as zero. Accepting others would give one digest
    // many spellings, and an identifier more than one text form.
    if acc & ((1 << bits) - 1) != 0 {
        return Err(CidError::InvalidDigest(
            "non-zero bits after the digest; an identifier has one text form",
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // covers: Cid, Cid::of
    #[test]
    fn round_trips_through_text() {
        let cid = Cid::of(b"hello world", HashAlg::Sha2_256);
        let text = cid.to_string();
        assert_eq!(text.parse::<Cid>().unwrap(), cid);
    }

    #[test]
    fn base32_matches_rfc4648_vectors_lowercased_unpadded() {
        // RFC 4648 section 10, with padding removed and lower-cased.
        assert_eq!(base32_lower(b"f"), "my");
        assert_eq!(base32_lower(b"fo"), "mzxq");
        assert_eq!(base32_lower(b"foo"), "mzxw6");
        assert_eq!(base32_lower(b"foob"), "mzxw6yq");
        assert_eq!(base32_lower(b"fooba"), "mzxw6ytb");
        assert_eq!(base32_lower(b"foobar"), "mzxw6ytboi");
    }

    // covers: Cid
    #[test]
    fn rejects_malformed_identifiers() {
        assert_eq!("nope".parse::<Cid>(), Err(CidError::MissingScheme));
        assert_eq!("pub:sha2-256".parse::<Cid>(), Err(CidError::Malformed));
        assert!(matches!(
            "pub:md5:aaaa".parse::<Cid>(),
            Err(CidError::UnknownAlgorithm(_))
        ));
        assert!(matches!(
            "pub:sha2-256:MZXW6".parse::<Cid>(),
            Err(CidError::InvalidDigest(_))
        ));
        assert!(matches!(
            "pub:sha2-256:mzxw6".parse::<Cid>(),
            Err(CidError::WrongDigestLength { .. })
        ));
    }

    // covers: Cid::of, Cid::verifies
    #[test]
    fn verifies_only_the_bytes_it_names() {
        let cid = Cid::of(b"a", HashAlg::Sha2_256);
        assert!(cid.verifies(b"a"));
        assert!(!cid.verifies(b"b"));
    }

    // covers: HashAlg::digest, Cid::of
    #[test]
    fn sha2_384_names_new_objects_and_round_trips() {
        // FIPS 180-4 example: SHA-384("abc").
        let want = "cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7";
        let want: Vec<u8> = (0..want.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(want.get(i..i + 2).unwrap(), 16).unwrap())
            .collect();
        assert_eq!(HashAlg::Sha2_384.digest(b"abc"), want);
        let cid = Cid::of(b"abc", HashAlg::DEFAULT);
        assert_eq!(cid.alg(), HashAlg::Sha2_384);
        let text = cid.to_string();
        assert!(text.starts_with("pub:sha2-384:"));
        assert_eq!(text.parse::<Cid>(), Ok(cid));
        // A sha2-256 digest under the sha2-384 name is refused.
        let short = Cid::of(b"abc", HashAlg::Sha2_256)
            .to_string()
            .replace("sha2-256", "sha2-384");
        assert!(matches!(
            short.parse::<Cid>(),
            Err(CidError::WrongDigestLength { .. })
        ));
    }

    // covers: Cid
    #[test]
    fn a_spare_character_after_the_digest_is_refused() {
        // Found by the cid_parse fuzz target: SHA-384's 48 bytes leave one
        // padding bit in 77 characters, so a 78th of zeros still decodes to
        // 48 bytes. It would give the identifier a second text form.
        let text = Cid::of(b"abc", HashAlg::Sha2_384).to_string();
        assert!(matches!(
            format!("{text}a").parse::<Cid>(),
            Err(CidError::InvalidDigest(_))
        ));
        let fuzzed = format!("pub:sha2-384:vvvv{}a", "4".repeat(73));
        assert!(matches!(
            fuzzed.parse::<Cid>(),
            Err(CidError::InvalidDigest(_))
        ));
        assert!(fuzzed.trim_end_matches('a').parse::<Cid>().is_ok());
        assert_eq!(base32_lower_decode("mzxw6ytboi"), Ok(b"foobar".to_vec()));
    }
}
