//! Emit the lineage containing an object (Section 6.1).
//!
//! `--authoritative` follows only edges signed by a key that also signed
//! the target -- the author's own revision history. `--full` additionally
//! includes third-party proposals to replace. The two are distinguished
//! because the specification requires it: a proposal is a much weaker
//! thing than a revision.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_graph::{Lineage, load};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-lineage",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Emit the lineage containing an object (Section 6.1).",
    usage: &["pub-lineage [--full | --authoritative] [--heads] [--dir DIR] CID"],
    examples: &[
        "pub-lineage --dir corpus pub:sha2-256:...",
        "pub-lineage --full --heads --dir corpus pub:sha2-256:...",
    ],
    options: &[
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
        Opt::flag(
            "authoritative",
            "follow only the author's own revisions (the default)",
        ),
        Opt::flag("full", "also follow third-party proposals to replace"),
        Opt::flag("heads", "print only the lineage's heads"),
    ],
    operands: Some(Operands {
        metavar: "CID",
        help: "an object in the lineage",
        many: false,
    }),
    commands: &[],
    writes: None,
};

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let dir = PathBuf::from(args.value("dir").unwrap_or("."));
    // The last of --full and --authoritative wins, as before.
    let mode = args
        .given()
        .iter()
        .rev()
        .find_map(|(k, _)| match *k {
            "full" => Some(Lineage::Full),
            "authoritative" => Some(Lineage::Authoritative),
            _ => None,
        })
        .unwrap_or(Lineage::Authoritative);
    let heads_only = args.flag("heads");

    let Some(target) = args.operands.first() else {
        return PROGRAM.fail(Code::Usage, "a CID is required");
    };
    let Ok(cid) = target.parse() else {
        return PROGRAM.fail(Code::Usage, format!("not a CID: {target}"));
    };

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };
    if graph.object(&cid).is_none() {
        return PROGRAM.fail(Code::NoInput, format!("not in the graph: {cid}"));
    }

    let view = graph.lineage(&cid, mode);
    let list = if heads_only {
        &view.heads
    } else {
        &view.members
    };
    for member in list {
        println!("{member}");
    }
    ExitCode::SUCCESS
}

/// 66 when the corpus could not be read; 1 when what was read breaks the
/// protocol, a violation, as the conformance suite has it.
fn load_code(e: &load::LoadError) -> Code {
    if matches!(e, load::LoadError::Io(_)) {
        Code::NoInput
    } else {
        Code::No
    }
}
