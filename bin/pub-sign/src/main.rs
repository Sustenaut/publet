//! Create and verify detached signatures (Section 4.4).
//!
//! The signed message is domain-separated:
//!
//! ```text
//! "pub/v1/sig" || 0x00 || purpose || 0x00 || canonical-bytes-of-target
//! ```
//!
//! `--purpose` is required on both sides and is compared before any
//! cryptography, so a signature made for one purpose cannot be presented as
//! a signature for another. There is no default, because a default would be
//! a claim about intent the signer never made.
//!
//! `--generate-key` and `--sign` are what this tool was missing: it could
//! compute the bytes a signature covers and check one handed to it, but
//! nothing here ever produced a real one from a private key, because
//! nothing here could generate a private key either. Deliberately the
//! lowest layer of that: raw hex in, raw hex out, no workspace, no object
//! store, no opinion about where a caller keeps the result. `porcelain`'s
//! `pub sign` is the layer that knows about `.publet/signing.key` and
//! writes a `sig` object.
//!
//! `--alg` names the algorithm: `mldsa87`, ML-DSA-87, the default, or
//! legacy `ed25519` (Section 18.8). Both take a 32-byte secret seed. An
//! Ed25519 signature still verifies with `--alg=ed25519`; making one, or an
//! Ed25519 key, needs `--legacy` too, so nothing new is Ed25519 by accident.
//!
//! `--prepare` and `--attach` are for a key held elsewhere, such as a KMS,
//! which signs ML-DSA-87's mu and never sees the object. `--prepare` prints
//! pubsign's sign request as JSON: `version`, `message_id` (the target's
//! CID), `purpose`, `key_ref`, `algorithm` (`mldsa87`), `public_key` and
//! `mu`, both hexadecimal. The signer signs `mu`. `--attach` checks the
//! signature it returns against the request's public key and the object,
//! and prints it only if it verifies.

use std::io::Read as _;
use std::process::ExitCode;

use publet_core::{Cid, HashAlg, SigAlg, sign, signing_message, verify, verifying_key};

const EXIT_VIOLATION: u8 = 1;
const EXIT_USAGE: u8 = 2;
const EXIT_IO: u8 = 4;

fn usage() -> ExitCode {
    eprintln!("usage: pub-sign --purpose=P --message < object.cbor");
    eprintln!("       pub-sign --purpose=P --sign --key=HEX < object.cbor");
    eprintln!("       pub-sign --purpose=P --verify --key=HEX --sig=HEX < object.cbor");
    eprintln!("       pub-sign --generate-key");
    eprintln!(
        "       pub-sign --purpose=P --prepare --key-ref=REF --key=HEX [--hash=H] < object.cbor"
    );
    eprintln!("       pub-sign --attach --request=FILE --sig=HEX [--hash=H] < object.cbor");
    eprintln!();
    eprintln!("  --alg=A          mldsa87 (the default) or ed25519, to verify a legacy signature");
    eprintln!("  --legacy         sign or generate with ed25519, which is legacy");
    eprintln!("  --message        emit the domain-separated bytes a signature covers");
    eprintln!("  --sign           produce a signature over those bytes with a secret key");
    eprintln!("  --verify         check a signature against those bytes");
    eprintln!("  --generate-key   print a new secret and public key, hex-encoded");
    eprintln!("  --prepare        print the sign request for a key held elsewhere (mldsa87)");
    eprintln!("  --attach         check a signature for a prepared request, and print it");
    eprintln!("  --hash=H         the target's CID algorithm for --prepare/--attach (sha2-384)");
    ExitCode::from(EXIT_USAGE)
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut acc, b| {
        use std::fmt::Write as _;
        let _ = write!(acc, "{b:02x}");
        acc
    })
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let bytes: Vec<&str> = text
        .as_bytes()
        .chunks(2)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect();
    bytes
        .iter()
        .map(|pair| u8::from_str_radix(pair, 16).ok())
        .collect()
}

/// A fresh 32-byte secret seed, from the OS's own CSPRNG -- never a
/// pseudo-random source this binary seeds itself, which is exactly the
/// mistake that has broken Ed25519 keys in the wild before.
///
/// # Errors
///
/// Returns a message if the OS cannot supply randomness.
fn generate_key() -> Result<[u8; 32], String> {
    let mut seed = [0u8; 32];
    getrandom::getrandom(&mut seed)
        .map_err(|e| format!("could not read system randomness: {e}"))?;
    Ok(seed)
}

fn run_generate(alg: SigAlg) -> ExitCode {
    let seed = match generate_key() {
        Ok(seed) => seed,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    match verifying_key(alg, &seed) {
        Ok(public) => {
            println!("secret {}", to_hex(&seed));
            println!("public {}", to_hex(&public));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(EXIT_VIOLATION)
        }
    }
}

fn run_sign(alg: SigAlg, purpose: &str, key: Option<String>, target: &[u8]) -> ExitCode {
    let Some(key) = key else {
        eprintln!("--key is required with --sign");
        return usage();
    };
    let Some(key) = from_hex(&key) else {
        eprintln!("--key must be hexadecimal");
        return ExitCode::from(EXIT_USAGE);
    };
    match sign(alg, &key, purpose, target) {
        Ok(signature) => {
            println!("{}", to_hex(&signature));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(EXIT_VIOLATION)
        }
    }
}

fn run_verify(
    alg: SigAlg,
    purpose: &str,
    key: Option<String>,
    signature: Option<String>,
    target: &[u8],
) -> ExitCode {
    let (Some(key), Some(signature)) = (key, signature) else {
        eprintln!("--key and --sig are required with --verify");
        return usage();
    };
    let (Some(key), Some(signature)) = (from_hex(&key), from_hex(&signature)) else {
        eprintln!("--key and --sig must be hexadecimal");
        return ExitCode::from(EXIT_USAGE);
    };
    match verify(alg, &key, &signature, purpose, purpose, target) {
        Ok(()) => {
            println!("ok {purpose}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(EXIT_VIOLATION)
        }
    }
}

fn run_prepare(
    purpose: &str,
    key_ref: Option<String>,
    key: Option<String>,
    hash: HashAlg,
    target: &[u8],
) -> ExitCode {
    let (Some(key_ref), Some(key)) = (key_ref, key) else {
        eprintln!("--key-ref and --key (the public key) are required with --prepare");
        return usage();
    };
    let Some(key) = from_hex(&key) else {
        eprintln!("--key must be hexadecimal");
        return ExitCode::from(EXIT_USAGE);
    };
    let cid = Cid::of(target, hash);
    match publet_core::prepare(&key_ref, &key, &cid, purpose, target) {
        Ok(request) => {
            println!("{}", request.to_json());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(EXIT_VIOLATION)
        }
    }
}

fn run_attach(
    request: Option<String>,
    signature: Option<String>,
    hash: HashAlg,
    target: &[u8],
) -> ExitCode {
    let (Some(request), Some(signature)) = (request, signature) else {
        eprintln!("--request and --sig are required with --attach");
        return usage();
    };
    let Some(signature) = from_hex(&signature) else {
        eprintln!("--sig must be hexadecimal");
        return ExitCode::from(EXIT_USAGE);
    };
    let text = match std::fs::read_to_string(&request) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("cannot read {request}: {e}");
            return ExitCode::from(EXIT_IO);
        }
    };
    let request = match publet_core::pubsign::SignRequest::from_json(&text) {
        Ok(request) => request,
        Err(e) => {
            eprintln!("{request}: {e}");
            return ExitCode::from(EXIT_VIOLATION);
        }
    };
    let cid = Cid::of(target, hash);
    match publet_core::attach(&request, &cid, target, &signature) {
        Ok(signature) => {
            println!("{}", to_hex(&signature));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(EXIT_VIOLATION)
        }
    }
}

#[allow(clippy::too_many_lines)] // one branch per flag, in the order usage() lists them
fn main() -> ExitCode {
    let mut purpose: Option<String> = None;
    let mut key: Option<String> = None;
    let mut signature: Option<String> = None;
    let mut show_message = false;
    let mut do_sign = false;
    let mut check = false;
    let mut do_generate = false;
    let mut do_prepare = false;
    let mut do_attach = false;
    let mut key_ref: Option<String> = None;
    let mut request: Option<String> = None;
    let mut alg = SigAlg::DEFAULT;
    let mut legacy = false;
    let mut hash = HashAlg::DEFAULT;

    for arg in std::env::args().skip(1) {
        if let Some(v) = arg.strip_prefix("--alg=") {
            let Some(a) = SigAlg::from_id(v) else {
                eprintln!("unknown signature algorithm: {v}");
                return ExitCode::from(EXIT_USAGE);
            };
            alg = a;
        } else if arg == "--legacy" {
            legacy = true;
            alg = SigAlg::Ed25519;
        } else if let Some(v) = arg.strip_prefix("--hash=") {
            let Some(h) = HashAlg::from_id(v) else {
                eprintln!("unknown hash algorithm: {v}");
                return ExitCode::from(EXIT_USAGE);
            };
            hash = h;
        } else if let Some(v) = arg.strip_prefix("--key-ref=") {
            key_ref = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--request=") {
            request = Some(v.to_owned());
        } else if arg == "--prepare" {
            do_prepare = true;
        } else if arg == "--attach" {
            do_attach = true;
        } else if let Some(v) = arg.strip_prefix("--purpose=") {
            purpose = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--key=") {
            key = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--sig=") {
            signature = Some(v.to_owned());
        } else if arg == "--message" {
            show_message = true;
        } else if arg == "--sign" {
            do_sign = true;
        } else if arg == "--verify" {
            check = true;
        } else if arg == "--generate-key" {
            do_generate = true;
        } else {
            eprintln!("unknown argument: {arg}");
            return usage();
        }
    }

    if alg.is_legacy() && !legacy && (do_generate || do_sign) {
        eprintln!(
            "{} is legacy: signing or generating with it needs --legacy",
            alg.id()
        );
        return ExitCode::from(EXIT_USAGE);
    }

    if do_generate {
        return run_generate(alg);
    }

    if do_attach {
        // The purpose is the request's: nothing on the command line can
        // change what the signature was prepared for.
        let mut target = Vec::new();
        if let Err(e) = std::io::stdin().read_to_end(&mut target) {
            eprintln!("cannot read stdin: {e}");
            return ExitCode::from(EXIT_IO);
        }
        return run_attach(request, signature, hash, &target);
    }

    let Some(purpose) = purpose else {
        eprintln!("--purpose is required; a signature covers a stated purpose");
        return usage();
    };

    let mut target = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut target) {
        eprintln!("cannot read stdin: {e}");
        return ExitCode::from(EXIT_IO);
    }

    let message = match signing_message(&purpose, &target) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(EXIT_VIOLATION);
        }
    };

    if show_message {
        println!("{}", to_hex(&message));
        return ExitCode::SUCCESS;
    }

    if do_prepare {
        return run_prepare(&purpose, key_ref, key, hash, &target);
    }

    if do_sign {
        return run_sign(alg, &purpose, key, &target);
    }

    if check {
        return run_verify(alg, &purpose, key, signature, &target);
    }

    usage()
}
