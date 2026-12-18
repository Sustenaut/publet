//! Produce and verify membership proofs.
//!
//! Three kinds, because one tree cannot do both jobs: inclusion and absence
//! over the sorted membership tree, consistency over the append-only log.

use std::io::Read as _;
use std::process::ExitCode;

use publet_algorithms::membership::{Membership, Proof, verify};
use publet_args::{Code, Opt, Program};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-proof",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Produce and verify a membership proof for one member of the CID lines on stdin.",
    usage: &["pub-proof --member CID [--verify] < cids"],
    examples: &["pub-ls --dir corpus | pub-proof --member pub:sha2-256:... --verify"],
    options: &[
        Opt::value(
            "member",
            "CID",
            "the member to prove present or absent (required)",
        ),
        Opt::flag(
            "verify",
            "check the proof against the root; exit 1 if it does not verify",
        ),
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
    let Some(member) = args.value("member").map(str::to_owned) else {
        return PROGRAM.fail(Code::Usage, "--member is required");
    };
    let check = args.flag("verify");

    let mut input = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut input) {
        return PROGRAM.fail(Code::NoInput, format!("cannot read stdin: {e}"));
    }
    let members = Membership::new(
        input
            .lines()
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty()),
    );

    let proof = members.prove(&member);
    // `Proof` is non-exhaustive, so a future variant must be handled here
    // rather than silently mislabelled.
    let kind = match &proof {
        Proof::Present { .. } => "present",
        Proof::Absent { .. } => "absent",
        _ => "unknown",
    };

    if check && !verify(&member, &proof, &members.root()) {
        return PROGRAM.fail(
            Code::No,
            "proof does not verify against the membership root",
        );
    }

    let hex = publet_algorithms::log::to_hex(&members.root());
    println!(
        r#"{{"member":"{member}","finding":"{kind}","root":"{hex}","size":{}}}"#,
        members.len()
    );
    ExitCode::SUCCESS
}
