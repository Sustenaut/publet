//! Detached signatures (Section 4.4).
//!
//! A signature is its own object referencing a target by identifier, so
//! signatures accrue to an object without changing its identifier (R3).
//! The signed message is domain-separated:
//!
//! ```text
//! "pub/v1/sig" || 0x00 || purpose || 0x00 || canonical-bytes-of-target
//! ```
//!
//! The separator matters more than it looks. Without it, a signature made
//! for one purpose could be presented as a signature for another, and an
//! endorsement could be replayed as a retraction. Section 4.4 therefore
//! requires rejecting a signature whose purpose does not match the context
//! it is being evaluated in, and [`verify`] takes the expected purpose as
//! an argument so that omitting the check is not possible.

use ed25519_dalek::{Signature, Signer as _, SigningKey, VerifyingKey};
use thiserror::Error;

/// The domain separation prefix.
const DOMAIN: &[u8] = b"pub/v1/sig";

/// A signature algorithm.
///
/// `mldsa87` signs everything new ([`SigAlg::DEFAULT`]): ML-DSA-87 (FIPS
/// 204), pure, with the empty context string, through
/// [pubsign](https://github.com/Sustenaut/pubsign). `ed25519` is legacy:
/// its signatures still verify, and [`accepted`] counts one only when a
/// current signature attests it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SigAlg {
    /// Ed25519: legacy, verify-only for new work.
    Ed25519,
    /// ML-DSA-87 (FIPS 204), the algorithm of new signatures.
    MlDsa87,
}

impl SigAlg {
    /// The algorithm new signatures and keys use: ML-DSA-87.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::SigAlg;
    ///
    /// assert_eq!(SigAlg::DEFAULT.id(), "mldsa87");
    /// ```
    pub const DEFAULT: SigAlg = SigAlg::MlDsa87;

    /// Whether this algorithm is legacy: what it signed still verifies,
    /// and it counts only when a current signature attests it.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::SigAlg;
    ///
    /// assert!(SigAlg::Ed25519.is_legacy());
    /// assert!(!SigAlg::MlDsa87.is_legacy());
    /// ```
    #[must_use]
    pub fn is_legacy(self) -> bool {
        matches!(self, Self::Ed25519)
    }

    fn pubsign(self) -> pubsign::Algorithm {
        match self {
            Self::Ed25519 => pubsign::Algorithm::Ed25519,
            Self::MlDsa87 => pubsign::Algorithm::MlDsa87,
        }
    }

    /// The in-band identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::SigAlg;
    ///
    /// assert_eq!(SigAlg::Ed25519.id(), "ed25519");
    /// ```
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Ed25519 => "ed25519",
            Self::MlDsa87 => "mldsa87",
        }
    }

    /// Resolve an in-band identifier.
    ///
    /// # Example
    ///
    /// ```
    /// use publet_core::SigAlg;
    ///
    /// assert_eq!(SigAlg::from_id("ed25519"), Some(SigAlg::Ed25519));
    /// assert_eq!(SigAlg::from_id("rsa"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "ed25519" => Some(Self::Ed25519),
            "mldsa87" => Some(Self::MlDsa87),
            _ => None,
        }
    }
}

/// Reasons a signature does not verify.
#[derive(Debug, Error, PartialEq, Eq, Clone)]
#[non_exhaustive]
pub enum SigError {
    /// The algorithm identifier is not implemented.
    #[error("unknown signature algorithm: {0}")]
    UnknownAlgorithm(String),

    /// The public key was not the right length or shape.
    #[error("malformed public key")]
    MalformedKey,

    /// The secret key was not the right length or shape.
    #[error("malformed secret key")]
    MalformedSecretKey,

    /// The signature was not the right length or shape.
    #[error("malformed signature")]
    MalformedSignature,

    /// The signature did not verify over the constructed message.
    #[error("signature does not verify")]
    BadSignature,

    /// The signature was made for a different purpose.
    #[error("purpose mismatch: signature is for {found:?}, context requires {expected:?}")]
    PurposeMismatch {
        /// The purpose recorded in the signature object.
        found: String,
        /// The purpose the evaluating context requires.
        expected: String,
    },

    /// A purpose contained the separator byte.
    #[error("purpose must not contain a NUL byte")]
    PurposeContainsNul,

    /// A sign request that is not this target's, or not well formed.
    #[error("sign request: {0}")]
    Request(String),

    /// The signature verifies, but the policy does not count it.
    #[error("not accepted: {0}")]
    NotAccepted(String),
}

impl From<pubsign::Error> for SigError {
    fn from(error: pubsign::Error) -> Self {
        match error {
            pubsign::Error::BadSignature | pubsign::Error::MuMismatch => Self::BadSignature,
            pubsign::Error::Length {
                what: "signature", ..
            } => Self::MalformedSignature,
            pubsign::Error::Length { what: "seed", .. } => Self::MalformedSecretKey,
            pubsign::Error::Length { .. } => Self::MalformedKey,
            pubsign::Error::NotAccepted(why) => Self::NotAccepted(why),
            other => Self::Request(other.to_string()),
        }
    }
}

/// What [`sign`] says of an empty purpose, in pubsign's words.
const EMPTY_PURPOSE: &str = "bad request: purpose is empty";

/// Construct the message a signature covers.
///
/// # Errors
///
/// Returns [`SigError::PurposeContainsNul`] if `purpose` contains `0x00`,
/// which would make the separated encoding ambiguous.
///
/// # Example
///
/// ```
/// use publet_core::{SigError, signing_message};
///
/// let message = signing_message("authored", b"target bytes")?;
/// assert_eq!(message, b"pub/v1/sig\0authored\0target bytes");
///
/// // A purpose may not contain the separator.
/// assert_eq!(signing_message("a\0b", b""), Err(SigError::PurposeContainsNul));
/// # Ok::<(), SigError>(())
/// ```
pub fn signing_message(purpose: &str, target_bytes: &[u8]) -> Result<Vec<u8>, SigError> {
    if purpose.as_bytes().contains(&0) {
        return Err(SigError::PurposeContainsNul);
    }
    let mut message = Vec::with_capacity(DOMAIN.len() + purpose.len() + target_bytes.len() + 2);
    message.extend_from_slice(DOMAIN);
    message.push(0);
    message.extend_from_slice(purpose.as_bytes());
    message.push(0);
    message.extend_from_slice(target_bytes);
    Ok(message)
}

/// Verify a detached signature over `target_bytes` for `expected_purpose`.
///
/// `found_purpose` is the purpose recorded in the signature object;
/// `expected_purpose` is what the calling context requires. They must
/// match, and the mismatch is reported before any cryptography is done.
///
/// # Errors
///
/// Fails only if one of these checks fails, in this order:
///
/// - [`SigError::PurposeMismatch`] if `found_purpose` is not
///   `expected_purpose`. No cryptography is done.
/// - [`SigError::PurposeContainsNul`] if the purpose contains `0x00`.
/// - [`SigError::MalformedKey`] if `public_key` is not a key of `alg`: for
///   ML-DSA-87, not 2,592 bytes; for Ed25519, not 32 bytes or not the
///   encoding of a curve point.
/// - [`SigError::MalformedSignature`] if `signature` is not the length of a
///   signature of `alg`: 4,627 bytes for ML-DSA-87, 64 for Ed25519.
/// - [`SigError::BadSignature`] if the signature does not verify over
///   [`signing_message`]`(found_purpose, target_bytes)`. For Ed25519 the
///   check is ed25519-dalek's `verify_strict`, as pubsign's is: a
///   signature by a small-order key, or with a non-canonical `R`, is
///   refused even where RFC 8032's cofactored check would accept it.
///
/// # Example
///
/// ```
/// use publet_core::{SigAlg, SigError, sign_legacy_ed25519, verify, verifying_key};
///
/// // A real seed comes from a random source, never a constant.
/// let seed = [7u8; 32];
/// let public = verifying_key(SigAlg::Ed25519, &seed)?;
/// let signature = sign_legacy_ed25519(&seed, "authored", b"object")?;
///
/// verify(SigAlg::Ed25519, &public, &signature, "authored", "authored", b"object")?;
///
/// // The purpose the signature was made for must be the one asked about...
/// assert!(matches!(
///     verify(SigAlg::Ed25519, &public, &signature, "authored", "retracted", b"object"),
///     Err(SigError::PurposeMismatch { .. }),
/// ));
/// // ...and the bytes must be the ones signed.
/// assert_eq!(
///     verify(SigAlg::Ed25519, &public, &signature, "authored", "authored", b"altered"),
///     Err(SigError::BadSignature),
/// );
/// # Ok::<(), SigError>(())
/// ```
pub fn verify(
    alg: SigAlg,
    public_key: &[u8],
    signature: &[u8],
    found_purpose: &str,
    expected_purpose: &str,
    target_bytes: &[u8],
) -> Result<(), SigError> {
    if found_purpose != expected_purpose {
        return Err(SigError::PurposeMismatch {
            found: found_purpose.to_owned(),
            expected: expected_purpose.to_owned(),
        });
    }
    let message = signing_message(found_purpose, target_bytes)?;
    match alg {
        SigAlg::Ed25519 => {
            let key_bytes: [u8; 32] = public_key.try_into().map_err(|_| SigError::MalformedKey)?;
            let key = VerifyingKey::from_bytes(&key_bytes).map_err(|_| SigError::MalformedKey)?;
            let sig_bytes: [u8; 64] = signature
                .try_into()
                .map_err(|_| SigError::MalformedSignature)?;
            let sig = Signature::from_bytes(&sig_bytes);
            // Strict (RFC 8032 with small-order keys and non-canonical
            // encodings refused), as pubsign verifies Ed25519, so the two
            // never disagree on a legacy signature.
            key.verify_strict(&message, &sig)
                .map_err(|_| SigError::BadSignature)
        }
        SigAlg::MlDsa87 => Ok(pubsign::Algorithm::MlDsa87.verify(public_key, &message, signature)?),
    }
}

/// Produce a detached signature over `target_bytes` for `purpose`.
///
/// ML-DSA-87 signing is hedged (FIPS 204): it mixes fresh randomness into
/// each signature, so signing the same key, purpose and target twice gives
/// two different signatures, both valid. Compare signatures by verifying
/// them, never by their bytes.
///
/// Ed25519 is legacy: verify-only for new work. `sign` still makes an
/// Ed25519 signature, exactly as 0.3.0 did, so that no caller on `^0.3`
/// breaks. Make one with [`sign_legacy_ed25519`] instead: it says what it
/// does, and it refuses an empty purpose. From 0.4.0, once the release
/// corpora sign with ML-DSA-87, `sign` will refuse Ed25519.
///
/// # Errors
///
/// For `SigAlg::Ed25519`, the first of these checks to fail, in this order:
///
/// - [`SigError::PurposeContainsNul`] if `purpose` contains `0x00`.
/// - [`SigError::MalformedSecretKey`] if `secret_key` is not a 32-byte
///   seed.
///
/// For ML-DSA-87, the first of these checks to fail, in this order:
///
/// - [`SigError::PurposeContainsNul`] if `purpose` contains `0x00`.
/// - [`SigError::MalformedSecretKey`] if `secret_key` is not a 32-byte
///   seed.
/// - [`SigError::Request`] if `purpose` is empty or pubsign refuses the
///   seed.
///
/// # Example
///
/// ```
/// use publet_core::{SigAlg, SigError, sign};
///
/// // A real seed comes from a random source, never a constant.
/// let seed = [7u8; 32];
/// let signature = sign(SigAlg::DEFAULT, &seed, "authored", b"object")?;
/// assert_eq!(signature.len(), 4627);
/// // Hedged: signing again gives a different signature, also valid.
/// assert_ne!(sign(SigAlg::DEFAULT, &seed, "authored", b"object")?, signature);
/// // An empty purpose is refused.
/// assert!(matches!(sign(SigAlg::DEFAULT, &seed, "", b"object"), Err(SigError::Request(_))));
/// # Ok::<(), publet_core::SigError>(())
/// ```
pub fn sign(
    alg: SigAlg,
    secret_key: &[u8],
    purpose: &str,
    target_bytes: &[u8],
) -> Result<Vec<u8>, SigError> {
    let message = signing_message(purpose, target_bytes)?;
    match alg {
        // Legacy, signed as in 0.3.0 (an empty purpose included) until
        // 0.4.0 refuses it: new code calls `sign_legacy_ed25519`.
        SigAlg::Ed25519 => {
            let key_bytes: [u8; 32] = secret_key
                .try_into()
                .map_err(|_| SigError::MalformedSecretKey)?;
            Ok(SigningKey::from_bytes(&key_bytes)
                .sign(&message)
                .to_bytes()
                .to_vec())
        }
        SigAlg::MlDsa87 => {
            let signer = pubsign::LocalSigner::from_seed("publet", secret_key)?;
            Ok(pubsign::sign(&signer, "publet", purpose, &message)?.signature)
        }
    }
}

/// Produce a legacy Ed25519 signature over `target_bytes` for `purpose`,
/// which [`sign`] will refuse from 0.4.0.
///
/// Ed25519 is verify-only for new work. This exists, named for what it
/// does, for the few places that still must make one: an Ed25519 key's own
/// signature over the key that succeeds it (Section 10.5), signing by a
/// corpus that still holds an Ed25519 key until it moves, and the RFC 8032
/// test vectors. Ed25519 signing is deterministic (RFC 8032).
///
/// # Errors
///
/// The first of these checks to fail, in this order:
///
/// - [`SigError::PurposeContainsNul`] if `purpose` contains `0x00`.
/// - [`SigError::MalformedSecretKey`] if `secret_key` is not a 32-byte
///   seed.
/// - [`SigError::Request`] if `purpose` is empty, as [`sign`] refuses it
///   for ML-DSA-87 (and, for Ed25519, does not yet).
///
/// # Example
///
/// ```
/// use publet_core::{SigAlg, sign, sign_legacy_ed25519};
///
/// // A real seed comes from a random source, never a constant.
/// let seed = [7u8; 32];
/// let signature = sign_legacy_ed25519(&seed, "rotation", b"new key")?;
/// assert_eq!(signature.len(), 64);
/// // Deterministic: the same key, purpose and bytes give the same signature.
/// assert_eq!(sign_legacy_ed25519(&seed, "rotation", b"new key")?, signature);
/// // `sign` still makes the same one, until 0.4.0 refuses it.
/// assert_eq!(sign(SigAlg::Ed25519, &seed, "rotation", b"new key")?, signature);
/// // Only the named signer refuses an empty purpose.
/// assert!(sign_legacy_ed25519(&seed, "", b"new key").is_err());
/// assert!(sign(SigAlg::Ed25519, &seed, "", b"new key").is_ok());
/// # Ok::<(), publet_core::SigError>(())
/// ```
pub fn sign_legacy_ed25519(
    secret_key: &[u8],
    purpose: &str,
    target_bytes: &[u8],
) -> Result<Vec<u8>, SigError> {
    let message = signing_message(purpose, target_bytes)?;
    let key_bytes: [u8; 32] = secret_key
        .try_into()
        .map_err(|_| SigError::MalformedSecretKey)?;
    // An empty purpose is refused, as pubsign refuses it for ML-DSA-87: a
    // signature always says what it is for.
    if purpose.is_empty() {
        return Err(SigError::Request(EMPTY_PURPOSE.to_owned()));
    }
    let signing_key = SigningKey::from_bytes(&key_bytes);
    Ok(signing_key.sign(&message).to_bytes().to_vec())
}

/// Derive the public key matching a secret key.
///
/// Lets a caller holding a freshly generated seed (bytes only -- generating
/// them is not this crate's concern, since that needs an RNG source, not
/// cryptography) obtain the public half without reaching past this module
/// into `ed25519_dalek` directly.
///
/// # Errors
///
/// - [`SigError::MalformedSecretKey`] if `secret_key` is not a 32-byte
///   seed, for either algorithm.
/// - [`SigError::Request`] if pubsign refuses an ML-DSA-87 seed.
///
/// # Example
///
/// ```
/// use publet_core::{SigAlg, SigError, verifying_key};
///
/// let public = verifying_key(SigAlg::Ed25519, &[7u8; 32])?;
/// assert_eq!(public.len(), 32);
///
/// // A seed must be exactly 32 bytes.
/// assert_eq!(verifying_key(SigAlg::Ed25519, &[7u8; 31]), Err(SigError::MalformedSecretKey));
/// # Ok::<(), SigError>(())
/// ```
pub fn verifying_key(alg: SigAlg, secret_key: &[u8]) -> Result<Vec<u8>, SigError> {
    match alg {
        SigAlg::Ed25519 => {
            let key_bytes: [u8; 32] = secret_key
                .try_into()
                .map_err(|_| SigError::MalformedSecretKey)?;
            let signing_key = SigningKey::from_bytes(&key_bytes);
            Ok(signing_key.verifying_key().as_bytes().to_vec())
        }
        SigAlg::MlDsa87 => {
            use pubsign::Signer as _;
            Ok(pubsign::LocalSigner::from_seed("publet", secret_key)?
                .public_key()
                .to_vec())
        }
    }
}

/// A key held elsewhere, known here by its name and public key: enough to
/// prepare a request for it, never to sign.
struct Elsewhere<'a> {
    key_ref: &'a str,
    public_key: &'a [u8],
}

impl pubsign::Signer for Elsewhere<'_> {
    fn key_ref(&self) -> &str {
        self.key_ref
    }
    fn algorithm(&self) -> pubsign::Algorithm {
        pubsign::Algorithm::MlDsa87
    }
    fn public_key(&self) -> &[u8] {
        self.public_key
    }
    fn sign(&self, _: &pubsign::SignRequest, _: &[u8]) -> Result<Vec<u8>, pubsign::Error> {
        Err(pubsign::Error::Backend(
            "this key signs elsewhere".to_owned(),
        ))
    }
}

/// The request that has a key held elsewhere (a KMS) sign `target` for
/// `purpose`: pubsign's [`SignRequest`](pubsign::SignRequest), whose JSON
/// (`to_json`) carries the target's identifier as `message_id`, the
/// purpose, the key's name, its ML-DSA-87 public key and mu, the 64 bytes
/// the key signs instead of the message. mu is computed over the same
/// domain-separated message [`verify`] checks, so a signature over mu is a
/// signature over [`signing_message`].
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, SigAlg};
///
/// let target = b"canonical bytes";
/// let cid = Cid::of(target, HashAlg::DEFAULT);
/// let public_key = publet_core::verifying_key(SigAlg::MlDsa87, &[3; 32])?;
/// let request = publet_core::prepare("kms-key", &public_key, &cid, "endorse", target)?;
/// assert_eq!(request.message_id, cid.to_string());
/// assert_eq!(request.mu.len(), 64);
/// assert!(request.to_json().contains(r#""algorithm":"mldsa87""#));
/// # Ok::<(), publet_core::SigError>(())
/// ```
///
/// # Errors
///
/// Fails only if `purpose` contains a NUL byte
/// ([`SigError::PurposeContainsNul`]), `public_key` is not an ML-DSA-87
/// public key ([`SigError::MalformedKey`]), or `key_ref` or `purpose` is
/// empty ([`SigError::Request`]).
pub fn prepare(
    key_ref: &str,
    public_key: &[u8],
    target: &crate::Cid,
    purpose: &str,
    target_bytes: &[u8],
) -> Result<pubsign::SignRequest, SigError> {
    let message = signing_message(purpose, target_bytes)?;
    let key = Elsewhere {
        key_ref,
        public_key,
    };
    Ok(pubsign::prepare(
        &key,
        &target.to_string(),
        purpose,
        &message,
    )?)
}

/// `signature`, from the key `request` names, once it verifies against
/// the request's public key and `target_bytes` signed for the request's
/// purpose. Nothing a signer returns is taken on trust.
///
/// # Example
///
/// ```
/// use publet_core::{Cid, HashAlg, SigAlg, SigError};
///
/// let seed = [3; 32];
/// let target = b"canonical bytes";
/// let cid = Cid::of(target, HashAlg::DEFAULT);
/// let public_key = publet_core::verifying_key(SigAlg::MlDsa87, &seed)?;
/// let request = publet_core::prepare("kms-key", &public_key, &cid, "endorse", target)?;
///
/// // A signature over the same message, as a KMS would make from mu.
/// let signature = publet_core::sign(SigAlg::MlDsa87, &seed, "endorse", target)?;
/// assert_eq!(publet_core::attach(&request, &cid, target, &signature)?, signature);
///
/// // The same signature over other bytes is refused.
/// assert_eq!(
///     publet_core::attach(&request, &cid, b"other bytes", &signature),
///     Err(SigError::BadSignature)
/// );
/// // So is the request presented for another target.
/// let other = Cid::of(b"other bytes", HashAlg::DEFAULT);
/// assert!(matches!(
///     publet_core::attach(&request, &other, b"other bytes", &signature),
///     Err(SigError::Request(_))
/// ));
/// # Ok::<(), publet_core::SigError>(())
/// ```
///
/// # Errors
///
/// Fails only if one of these checks fails, in this order:
///
/// - [`SigError::Request`] if `target` is not the target the request was
///   prepared for.
/// - [`SigError::PurposeContainsNul`] if the request's purpose contains
///   `0x00`.
/// - [`SigError::Request`] or [`SigError::MalformedKey`] if the request is
///   not well formed.
/// - [`SigError::MalformedSignature`] if the signature is not an ML-DSA-87
///   signature's length.
/// - [`SigError::BadSignature`] if it does not verify.
pub fn attach(
    request: &pubsign::SignRequest,
    target: &crate::Cid,
    target_bytes: &[u8],
    signature: &[u8],
) -> Result<Vec<u8>, SigError> {
    if request.message_id != target.to_string() {
        return Err(SigError::Request(format!(
            "the request is for {}, not {target}",
            request.message_id
        )));
    }
    let message = signing_message(&request.purpose, target_bytes)?;
    Ok(pubsign::attach(request, &message, signature)?.signature)
}

/// Whether `policy` counts a verified signature by `alg`: a current
/// algorithm always, a legacy one only when `attested` (a current
/// signature attests it), never by its date.
///
/// # Example
///
/// ```
/// use publet_core::{SigAlg, SigError, accepted};
///
/// let policy = pubsign::Policy::default();
/// assert_eq!(accepted(&policy, SigAlg::MlDsa87, false), Ok(()));
/// assert_eq!(accepted(&policy, SigAlg::Ed25519, true), Ok(()));
/// assert!(matches!(accepted(&policy, SigAlg::Ed25519, false), Err(SigError::NotAccepted(_))));
/// ```
///
/// # Errors
///
/// Fails only if the policy does not count it ([`SigError::NotAccepted`]).
pub fn accepted(policy: &pubsign::Policy, alg: SigAlg, attested: bool) -> Result<(), SigError> {
    Ok(policy.check(alg.pubsign(), attested)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> SigningKey {
        // A fixed seed: these tests assert on behaviour, not on secrecy.
        SigningKey::from_bytes(&[7u8; 32])
    }

    // covers: signing_message, verify
    #[test]
    fn verifies_a_correct_signature() {
        let sk = key();
        let target = b"canonical bytes";
        let msg = signing_message("endorse", target).unwrap();
        let sig = sk.sign(&msg);
        assert!(
            verify(
                SigAlg::Ed25519,
                sk.verifying_key().as_bytes(),
                &sig.to_bytes(),
                "endorse",
                "endorse",
                target,
            )
            .is_ok()
        );
    }

    // covers: signing_message, verify
    #[test]
    fn rejects_a_signature_replayed_under_another_purpose() {
        let sk = key();
        let target = b"canonical bytes";
        let msg = signing_message("endorse", target).unwrap();
        let sig = sk.sign(&msg);

        // Presented honestly but in the wrong context.
        assert!(matches!(
            verify(
                SigAlg::Ed25519,
                sk.verifying_key().as_bytes(),
                &sig.to_bytes(),
                "endorse",
                "retract",
                target,
            ),
            Err(SigError::PurposeMismatch { .. })
        ));

        // Relabelled to match the context: the domain separation defeats it.
        assert!(matches!(
            verify(
                SigAlg::Ed25519,
                sk.verifying_key().as_bytes(),
                &sig.to_bytes(),
                "retract",
                "retract",
                target,
            ),
            Err(SigError::BadSignature)
        ));
    }

    // covers: signing_message, verify
    #[test]
    fn rejects_a_signature_over_different_bytes() {
        let sk = key();
        let msg = signing_message("endorse", b"original").unwrap();
        let sig = sk.sign(&msg);
        assert_eq!(
            verify(
                SigAlg::Ed25519,
                sk.verifying_key().as_bytes(),
                &sig.to_bytes(),
                "endorse",
                "endorse",
                b"tampered",
            ),
            Err(SigError::BadSignature)
        );
    }

    // covers: signing_message
    #[test]
    fn purposes_cannot_be_made_ambiguous() {
        assert_eq!(
            signing_message("a\0b", b""),
            Err(SigError::PurposeContainsNul)
        );
        // Without separation, ("ab", "c") and ("a", "bc") would collide.
        let x = signing_message("ab", b"c").unwrap();
        let y = signing_message("a", b"bc").unwrap();
        assert_ne!(x, y);
    }

    // covers: verify
    #[test]
    fn rejects_malformed_inputs() {
        let sk = key();
        assert_eq!(
            verify(SigAlg::Ed25519, b"short", &[0u8; 64], "p", "p", b""),
            Err(SigError::MalformedKey)
        );
        assert_eq!(
            verify(
                SigAlg::Ed25519,
                sk.verifying_key().as_bytes(),
                b"short",
                "p",
                "p",
                b""
            ),
            Err(SigError::MalformedSignature)
        );
    }

    // covers: sign_legacy_ed25519, verify
    #[test]
    fn a_signature_this_module_produces_verifies_against_itself() {
        let sk = key();
        let target = b"canonical bytes";
        let produced = sign_legacy_ed25519(sk.to_bytes().as_slice(), "authored", target).unwrap();
        assert!(
            verify(
                SigAlg::Ed25519,
                sk.verifying_key().as_bytes(),
                &produced,
                "authored",
                "authored",
                target,
            )
            .is_ok()
        );
    }

    // covers: sign, sign_legacy_ed25519
    // ML-DSA-87 and the named legacy signer refuse to sign for no purpose,
    // alike; `sign` with Ed25519 still signs for one, as 0.3.0 did.
    #[test]
    fn an_empty_purpose_is_refused_by_ml_dsa_87_and_the_legacy_signer() {
        let mldsa = sign(SigAlg::MlDsa87, &[5u8; 32], "", b"target").unwrap_err();
        let ed = sign_legacy_ed25519(&[5u8; 32], "", b"target").unwrap_err();
        assert_eq!(ed, SigError::Request(EMPTY_PURPOSE.to_owned()));
        assert_eq!(mldsa, ed);
        assert_eq!(
            sign(SigAlg::Ed25519, &[5u8; 32], "", b"target").map(|s| s.len()),
            Ok(64)
        );
    }

    // covers: verify
    // A signature valid under RFC 8032's cofactored check but made with a
    // small-order public key is refused, as pubsign refuses it.
    #[test]
    fn verify_refuses_a_small_order_ed25519_key() {
        // The identity point: every signature (R = identity, S = 0) passes
        // the lax check for any message.
        let mut public = [0u8; 32];
        public[0] = 1;
        let mut signature = [0u8; 64];
        signature[0] = 1;
        assert_eq!(
            verify(SigAlg::Ed25519, &public, &signature, "p", "p", b"anything"),
            Err(SigError::BadSignature)
        );
    }

    // covers: sign_legacy_ed25519
    #[test]
    fn sign_rejects_a_malformed_secret_key() {
        assert_eq!(
            sign_legacy_ed25519(b"short", "p", b""),
            Err(SigError::MalformedSecretKey)
        );
    }

    // covers: sign, sign_legacy_ed25519
    // Until 0.4.0, `sign` makes the same Ed25519 signature as 0.3.0 did,
    // and as the named legacy signer does; it verifies.
    #[test]
    fn sign_still_makes_the_legacy_signers_ed25519_signature() {
        let made = sign_legacy_ed25519(&[5u8; 32], "endorse", b"target").unwrap();
        assert_eq!(
            sign(SigAlg::Ed25519, &[5u8; 32], "endorse", b"target"),
            Ok(made.clone())
        );
        assert_eq!(
            sign(SigAlg::Ed25519, b"short", "endorse", b"target"),
            Err(SigError::MalformedSecretKey)
        );
        let public = verifying_key(SigAlg::Ed25519, &[5u8; 32]).unwrap();
        assert!(
            verify(
                SigAlg::Ed25519,
                &public,
                &made,
                "endorse",
                "endorse",
                b"target"
            )
            .is_ok()
        );
    }

    // covers: sign, verify, verifying_key
    #[test]
    fn mldsa87_signs_and_verifies_for_its_purpose_only() {
        let seed = [5u8; 32];
        let public_key = verifying_key(SigAlg::MlDsa87, &seed).unwrap();
        assert_eq!(public_key.len(), 2592);
        let signature = sign(SigAlg::MlDsa87, &seed, "endorse", b"target").unwrap();
        assert_eq!(signature.len(), 4627);
        assert_eq!(
            verify(
                SigAlg::MlDsa87,
                &public_key,
                &signature,
                "endorse",
                "endorse",
                b"target"
            ),
            Ok(())
        );
        assert_eq!(
            verify(
                SigAlg::MlDsa87,
                &public_key,
                &signature,
                "retract",
                "retract",
                b"target"
            ),
            Err(SigError::BadSignature)
        );
        assert_eq!(
            verify(
                SigAlg::MlDsa87,
                &public_key,
                &signature,
                "endorse",
                "endorse",
                b"other"
            ),
            Err(SigError::BadSignature)
        );
        assert_eq!(
            verify(
                SigAlg::MlDsa87,
                public_key.get(..100).unwrap(),
                &signature,
                "endorse",
                "endorse",
                b"target"
            ),
            Err(SigError::MalformedKey)
        );
        assert_eq!(
            verify(
                SigAlg::MlDsa87,
                &public_key,
                signature.get(..100).unwrap(),
                "endorse",
                "endorse",
                b"target"
            ),
            Err(SigError::MalformedSignature)
        );
        assert_eq!(
            sign(SigAlg::MlDsa87, &[5u8; 31], "endorse", b"target"),
            Err(SigError::MalformedSecretKey)
        );
    }

    // covers: prepare, attach
    #[test]
    fn a_prepared_request_is_pubsigns_json_and_attaches_only_its_target() {
        let seed = [6u8; 32];
        let target = b"canonical bytes";
        let cid = crate::Cid::of(target, crate::HashAlg::DEFAULT);
        let public_key = verifying_key(SigAlg::MlDsa87, &seed).unwrap();
        let request = prepare(
            "projects/p/locations/l/keyRings/release-keys/cryptoKeys/k/cryptoKeyVersions/1",
            &public_key,
            &cid,
            "release",
            target,
        )
        .unwrap();
        // The JSON the engine reads: pubsign's request, field for field.
        let json: serde_json::Value = serde_json::from_str(&request.to_json()).unwrap();
        let fields: Vec<&str> = json
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(fields.len(), 7);
        for field in [
            "version",
            "message_id",
            "purpose",
            "key_ref",
            "algorithm",
            "public_key",
            "mu",
        ] {
            assert!(fields.contains(&field), "{field} missing from {fields:?}");
        }
        assert_eq!(*json.get("message_id").unwrap(), cid.to_string());
        assert_eq!(*json.get("algorithm").unwrap(), "mldsa87");
        // mu is over the domain-separated message, not the bare target.
        let message = signing_message("release", target).unwrap();
        let mu = pubsign::mldsa87::external_mu(&public_key, &message).unwrap();
        assert_eq!(request.mu, mu.to_vec());
        // Its round trip through JSON is the same request.
        let back = pubsign::SignRequest::from_json(&request.to_json()).unwrap();
        let signature = sign(SigAlg::MlDsa87, &seed, "release", target).unwrap();
        assert_eq!(
            attach(&back, &cid, target, &signature),
            Ok(signature.clone())
        );
        // Another key's signature, or a broken one, is refused.
        let other = sign(SigAlg::MlDsa87, &[7u8; 32], "release", target).unwrap();
        assert_eq!(
            attach(&back, &cid, target, &other),
            Err(SigError::BadSignature)
        );
        assert_eq!(
            attach(&back, &cid, target, signature.get(..10).unwrap()),
            Err(SigError::MalformedSignature)
        );
        // A key that is not ML-DSA-87's gives no request.
        assert_eq!(
            prepare("k", &[0u8; 32], &cid, "release", target).unwrap_err(),
            SigError::MalformedKey
        );
        assert!(matches!(
            prepare("", &public_key, &cid, "release", target),
            Err(SigError::Request(_))
        ));
    }

    // covers: accepted, SigAlg::is_legacy
    #[test]
    fn legacy_ed25519_counts_only_when_attested() {
        let policy = pubsign::Policy::default();
        assert!(SigAlg::Ed25519.is_legacy());
        assert_eq!(accepted(&policy, SigAlg::MlDsa87, false), Ok(()));
        assert_eq!(accepted(&policy, SigAlg::Ed25519, true), Ok(()));
        assert!(matches!(
            accepted(&policy, SigAlg::Ed25519, false),
            Err(SigError::NotAccepted(_))
        ));
        assert_eq!(SigAlg::from_id("mldsa87"), Some(SigAlg::MlDsa87));
        assert_eq!(SigAlg::DEFAULT, SigAlg::MlDsa87);
    }
}
