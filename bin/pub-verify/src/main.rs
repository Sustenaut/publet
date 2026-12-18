//! Verify an object: canonical form, well-formed header, and identifier.
//!
//! With `--cid CID` the bytes are checked against that identifier, which
//! is the check Section 4.2 requires of anyone who fetched them. Without
//! it, the identifier is reported rather than confirmed, since there is
//! nothing to confirm it against.

use std::io::Read as _;
use std::process::ExitCode;

use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg, Object};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-verify",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Verify an object: canonical form, well-formed header, and identifier.",
    usage: &["pub-verify [--cid CID] < object.cbor"],
    examples: &[
        "pub-verify < object.cbor",
        "pub-verify --cid pub:sha2-256:... < object.cbor",
    ],
    options: &[Opt::value(
        "cid",
        "CID",
        "the identifier the bytes must have",
    )],
    operands: None,
    commands: &[],
    writes: None,
};

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let expected = match args.value("cid").map(str::parse::<Cid>) {
        None => None,
        Some(Ok(c)) => Some(c),
        Some(Err(e)) => return PROGRAM.fail(Code::Usage, e),
    };

    let mut input = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut input) {
        return PROGRAM.fail(Code::NoInput, format!("cannot read stdin: {e}"));
    }

    let parsed = match Object::parse(&input) {
        Ok(p) => p,
        Err(e) => return PROGRAM.fail(Code::No, e),
    };

    let cid = expected.unwrap_or_else(|| Cid::of(&input, HashAlg::Sha2_256));
    match parsed.verify(&cid) {
        Ok(v) => {
            println!("{} {} {}", cid, v.object().kind(), v.object().created());
            ExitCode::SUCCESS
        }
        Err(e) => PROGRAM.fail(Code::No, e),
    }
}
