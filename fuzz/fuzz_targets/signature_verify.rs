//! Signature checking on arbitrary keys, signatures and purposes, by both
//! algorithms, and attaching a signature to a prepared request.
//!
//! Keys, signatures and requests arrive from anyone: inside objects, or
//! from a signer that is not this program. Checking one must never panic,
//! whatever the lengths; it is simply valid or not. This reaches what
//! pubsign's own fuzzing does not: the purpose check, `signing_message`,
//! the mapping of pubsign's errors, and `attach`'s target check.
#![no_main]

use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;
use publet_core::{Cid, HashAlg, SigAlg, attach, verify};

#[derive(Arbitrary, Debug)]
struct Input {
    ml_dsa: bool,
    public_key: Vec<u8>,
    signature: Vec<u8>,
    found_purpose: String,
    expected_purpose: String,
    target: Vec<u8>,
    message_id_is_target: bool,
    message_id: String,
    mu: Vec<u8>,
}

fuzz_target!(|input: Input| {
    let alg = if input.ml_dsa {
        SigAlg::MlDsa87
    } else {
        SigAlg::Ed25519
    };
    let _ = verify(
        alg,
        &input.public_key,
        &input.signature,
        &input.found_purpose,
        &input.expected_purpose,
        &input.target,
    );

    let cid = Cid::of(&input.target, HashAlg::DEFAULT);
    let request = pubsign::SignRequest {
        version: pubsign::FORMAT_VERSION,
        message_id: if input.message_id_is_target {
            cid.to_string()
        } else {
            input.message_id
        },
        purpose: input.found_purpose,
        key_ref: "fuzz".to_owned(),
        algorithm: pubsign::Algorithm::MlDsa87,
        public_key: input.public_key,
        mu: input.mu,
    };
    let _ = attach(&request, &cid, &input.target, &input.signature);
});
