//! The settlement layer's command-line surface (Section 12).
//!
//! Settlement is optional, so this binary may be absent from a deployment
//! entirely. When it is present and no ledger is configured -- the default,
//! and the only configuration this implementation ships -- it refuses every
//! settlement and says why. That refusal is the observable form of the
//! optionality: everything else in the system keeps working.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg, Object};
use publet_settle::{Bounty, Ledger as _, NullLedger, Prohibition};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-settle",
    version: env!("CARGO_PKG_VERSION"),
    summary: "The settlement layer's command-line surface (Section 12).",
    usage: &[
        "pub-settle --prohibitions",
        "pub-settle --bounty FILE",
        "pub-settle --settle FILE [--qualifying CID]...",
    ],
    examples: &[
        "pub-settle --prohibitions",
        "pub-settle --bounty bounty.cbor",
    ],
    options: &[
        Opt::flag(
            "prohibitions",
            "list what settlement may never do, as JSON lines",
        ),
        Opt::value("bounty", "FILE", "read a bounty object and print its terms"),
        Opt::value(
            "settle",
            "FILE",
            "settle a bounty (refused: no ledger is configured)",
        ),
        Opt::value("qualifying", "CID", "a qualifying contribution to settle").many(),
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
    let prohibitions = args.flag("prohibitions");
    let bounty = args.value("bounty").map(PathBuf::from);
    let settle = args.value("settle").map(PathBuf::from);
    let mut qualifying: Vec<Cid> = Vec::new();
    for v in args.values("qualifying") {
        let Ok(cid) = v.parse() else {
            return PROGRAM.fail(Code::Usage, format!("not a CID: {v}"));
        };
        qualifying.push(cid);
    }
    if prohibitions {
        for prohibition in Prohibition::all() {
            println!(
                r#"{{"forbids":"{}","reason":"{}"}}"#,
                prohibition.id(),
                prohibition.reason().replace('"', "\\\"")
            );
        }
        return ExitCode::SUCCESS;
    }

    let Some(path) = bounty.or(settle.clone()) else {
        return PROGRAM.fail(
            Code::Usage,
            "give --prohibitions, --bounty FILE or --settle FILE",
        );
    };

    let bytes = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("cannot read {}: {e}", path.display());
            return Code::NoInput.into();
        }
    };
    let cid = Cid::of(&bytes, HashAlg::Sha2_256);
    let parsed = match Object::parse(&bytes).and_then(|p| p.verify(&cid)) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    };

    let read = match Bounty::from_object(parsed.object()) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    };

    if settle.is_none() {
        println!(
            r#"{{"kind":"{}","target":"{}","policy":"{}","base_share":{}}}"#,
            read.kind.id(),
            read.target,
            read.policy,
            read.review_share
        );
        return ExitCode::SUCCESS;
    }

    // No ledger is configured, and none can be: this implementation ships
    // the null one only. Choosing a chain is a deployment's decision and
    // the protocol takes no position on it (Section 12.1).
    match NullLedger.settle(&cid, &qualifying) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            Code::No.into()
        }
    }
}
