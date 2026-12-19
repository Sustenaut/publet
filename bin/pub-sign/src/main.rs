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

use publet_args::{Code, Opt, Program};
use publet_core::{
    Cid, HashAlg, SigAlg, sign, sign_legacy_ed25519, signing_message, verify, verifying_key,
};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-sign",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Create and verify detached signatures (Section 4.4).",
    usage: &[
        "pub-sign --purpose P --message < object.cbor",
        "pub-sign --purpose P --sign --key HEX < object.cbor",
        "pub-sign --purpose P --verify --key HEX --sig HEX < object.cbor",
        "pub-sign --generate-key",
        "pub-sign --purpose P --prepare --key-ref REF --key HEX [--hash H] < object.cbor",
        "pub-sign --attach --request FILE --sig HEX [--hash H] < object.cbor",
    ],
    examples: &[
        "pub-sign --generate-key",
        "pub-sign --purpose publish --message < object.cbor",
    ],
    options: &[
        Opt::value(
            "purpose",
            "P",
            "the purpose the signature covers (required, except with --attach and --generate-key)",
        ),
        Opt::flag(
            "message",
            "emit the domain-separated bytes a signature covers",
        ),
        Opt::flag(
            "sign",
            "produce a signature over those bytes with a secret key",
        ),
        Opt::flag("verify", "check a signature against those bytes"),
        Opt::flag(
            "generate-key",
            "print a new secret and public key, hex-encoded",
        ),
        Opt::flag(
            "prepare",
            "print the sign request for a key held elsewhere (mldsa87)",
        ),
        Opt::flag(
            "attach",
            "check a signature for a prepared request, and print it",
        ),
        Opt::value(
            "key",
            "HEX",
            "the key: secret with --sign, public with --verify and --prepare",
        ),
        Opt::value("sig", "HEX", "the signature, with --verify and --attach"),
        Opt::value("key-ref", "REF", "where the key is held, with --prepare"),
        Opt::value("request", "FILE", "the prepared request, with --attach"),
        Opt::value(
            "alg",
            "A",
            "mldsa87 (the default) or ed25519, to verify a legacy signature",
        ),
        Opt::flag("legacy", "sign or generate with ed25519, which is legacy"),
        Opt::value(
            "hash",
            "H",
            "the target's CID algorithm for --prepare and --attach (sha2-384)",
        ),
    ],
    operands: None,
    commands: &[],
    writes: None,
};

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
            return PROGRAM.fail(Code::Unavailable, e);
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
            Code::No.into()
        }
    }
}

fn run_sign(alg: SigAlg, purpose: &str, key: Option<String>, target: &[u8]) -> ExitCode {
    let Some(key) = key else {
        return PROGRAM.fail(Code::Usage, "--key is required with --sign");
    };
    let Some(key) = from_hex(&key) else {
        eprintln!("--key must be hexadecimal");
        return Code::Usage.into();
    };
    // `--legacy` is checked before this: an Ed25519 signature is made only
    // when asked for by name.
    let made = if alg.is_legacy() {
        sign_legacy_ed25519(&key, purpose, target)
    } else {
        sign(alg, &key, purpose, target)
    };
    match made {
        Ok(signature) => {
            println!("{}", to_hex(&signature));
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            Code::No.into()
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
        return PROGRAM.fail(Code::Usage, "--key and --sig are required with --verify");
    };
    let (Some(key), Some(signature)) = (from_hex(&key), from_hex(&signature)) else {
        eprintln!("--key and --sig must be hexadecimal");
        return Code::Usage.into();
    };
    match verify(alg, &key, &signature, purpose, purpose, target) {
        Ok(()) => {
            println!("ok {purpose}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            Code::No.into()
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
        return PROGRAM.fail(
            Code::Usage,
            "--key-ref and --key (the public key) are required with --prepare",
        );
    };
    let Some(key) = from_hex(&key) else {
        eprintln!("--key must be hexadecimal");
        return Code::Usage.into();
    };
    let cid = Cid::of(target, hash);
    match publet_core::prepare(&key_ref, &key, &cid, purpose, target) {
        Ok(request) => {
            println!("{}", request.to_json());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            Code::No.into()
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
        return PROGRAM.fail(
            Code::Usage,
            "--request and --sig are required with --attach",
        );
    };
    let Some(signature) = from_hex(&signature) else {
        eprintln!("--sig must be hexadecimal");
        return Code::Usage.into();
    };
    let text = match std::fs::read_to_string(&request) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("cannot read {request}: {e}");
            return Code::NoInput.into();
        }
    };
    let request = match publet_core::pubsign::SignRequest::from_json(&text) {
        Ok(request) => request,
        Err(e) => {
            eprintln!("{request}: {e}");
            return Code::No.into();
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
            Code::No.into()
        }
    }
}

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let purpose = args.value("purpose").map(str::to_owned);
    let key = args.value("key").map(str::to_owned);
    let signature = args.value("sig").map(str::to_owned);
    let key_ref = args.value("key-ref").map(str::to_owned);
    let request = args.value("request").map(str::to_owned);
    let show_message = args.flag("message");
    let do_sign = args.flag("sign");
    let check = args.flag("verify");
    let do_generate = args.flag("generate-key");
    let do_prepare = args.flag("prepare");
    let do_attach = args.flag("attach");
    let legacy = args.flag("legacy");
    // --legacy means ed25519 and --alg names one; the later one wins, as before.
    let mut alg = SigAlg::DEFAULT;
    for (name, value) in args.given() {
        match (*name, value.as_deref()) {
            ("legacy", _) => alg = SigAlg::Ed25519,
            ("alg", Some(v)) => {
                let Some(a) = SigAlg::from_id(v) else {
                    return PROGRAM.fail(Code::Usage, format!("unknown signature algorithm: {v}"));
                };
                alg = a;
            }
            _ => {}
        }
    }
    let hash = match args.value("hash") {
        None => HashAlg::DEFAULT,
        Some(v) => match HashAlg::from_id(v) {
            Some(h) => h,
            None => return PROGRAM.fail(Code::Usage, format!("unknown hash algorithm: {v}")),
        },
    };

    if alg.is_legacy() && !legacy && (do_generate || do_sign) {
        eprintln!(
            "{} is legacy: signing or generating with it needs --legacy",
            alg.id()
        );
        return Code::Usage.into();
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
            return Code::NoInput.into();
        }
        return run_attach(request, signature, hash, &target);
    }

    let Some(purpose) = purpose else {
        return PROGRAM.fail(
            Code::Usage,
            "--purpose is required; a signature covers a stated purpose",
        );
    };

    let mut target = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut target) {
        eprintln!("cannot read stdin: {e}");
        return Code::NoInput.into();
    }

    let message = match signing_message(&purpose, &target) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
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

    PROGRAM.fail(
        Code::Usage,
        "give one of --message, --sign, --verify, --prepare, --attach or --generate-key",
    )
}
