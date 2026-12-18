//! Emit the content identifier of an object read on stdin.
//!
//! The bytes are validated first: a CID computed over non-canonical bytes
//! would name an object that cannot legitimately exist.

use std::io::Read as _;
use std::process::ExitCode;

use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-cid",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Emit the content identifier of an object read on stdin.",
    usage: &["pub-cid [--alg ALG] < object.cbor"],
    examples: &[
        "pub-cid < object.cbor",
        "pub-cid --alg sha2-256 < object.cbor",
    ],
    options: &[Opt::value(
        "alg",
        "ALG",
        "the hash algorithm (default sha2-256)",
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
    let alg = match args.value("alg") {
        None => HashAlg::Sha2_256,
        Some(id) => match HashAlg::from_id(id) {
            Some(a) => a,
            None => return PROGRAM.fail(Code::Usage, format!("unknown hash algorithm: {id}")),
        },
    };

    let mut input = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut input) {
        return PROGRAM.fail(Code::NoInput, format!("cannot read stdin: {e}"));
    }

    if let Err(err) = publet_core::cbor::decode(&input) {
        eprintln!("rule: {}", err.rule());
        eprintln!("{err}");
        return Code::No.into();
    }

    println!("{}", Cid::of(&input, alg));
    ExitCode::SUCCESS
}
