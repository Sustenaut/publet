//! Compute a membership root from CID lines on stdin.
//!
//! Reads the default stream format, so it composes directly with `pub-ls`.

use std::io::{BufRead as _, Read as _};
use std::process::ExitCode;

use publet_algorithms::membership::Membership;
use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-merkle",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Compute a membership root from CID lines on stdin.",
    usage: &["pub-merkle [--cid | --hex] < cids"],
    examples: &[
        "pub-ls --dir corpus | pub-merkle",
        "pub-ls --dir corpus | pub-merkle --hex",
    ],
    options: &[
        Opt::flag("cid", "print the root as a CID (the default)"),
        Opt::flag("hex", "print the root as hex"),
    ],
    operands: None,
    commands: &[],
    writes: None,
};

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    // The last of --cid and --hex wins, as before.
    let as_cid = args.given().iter().rev().find_map(|(k, _)| match *k {
        "cid" => Some(true),
        "hex" => Some(false),
        _ => None,
    });

    let mut input = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut input) {
        return PROGRAM.fail(Code::NoInput, format!("cannot read stdin: {e}"));
    }

    let members: Vec<String> = input
        .as_bytes()
        .lines()
        .map_while(Result::ok)
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect();

    let root = Membership::new(members).root();
    if as_cid.unwrap_or(true) {
        let Some(cid) = Cid::from_digest(HashAlg::Sha2_256, &root) else {
            return PROGRAM.fail(Code::Bug, "digest length does not match the algorithm");
        };
        println!("{cid}");
    } else {
        let hex = publet_algorithms::log::to_hex(&root);
        println!("{hex}");
    }
    ExitCode::SUCCESS
}
