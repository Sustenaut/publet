//! Structural authoring tests for a claim (Section 5.7).
//!
//! Findings are warnings, not validity rules: a flagged claim is still a
//! valid claim. Exit 0 when clean, 1 when anything fired, so the command
//! composes in a pipeline that wants only well-formed claims.

use std::io::{BufRead as _, IsTerminal as _};
use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_core::Cid;
use publet_graph::{check_in, load};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-lint",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Run the structural authoring tests on claims (Section 5.7); exit 1 when any fired.",
    usage: &[
        "pub-lint [--dir DIR] [CID...]",
        "pub-lint [--dir DIR] < cids",
    ],
    examples: &[
        "pub-lint --dir corpus pub:sha2-256:...",
        "pub-ls --dir corpus | pub-lint --dir corpus",
    ],
    options: &[Opt::value("dir", "DIR", "the corpus directory (default .)")],
    operands: Some(Operands {
        metavar: "CID",
        help: "a claim to test; read from stdin when none is given",
        many: true,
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
    let mut targets = args.operands.clone();

    if targets.is_empty() && !std::io::stdin().is_terminal() {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                targets.push(trimmed.to_owned());
            }
        }
    }

    // Every target is a CID before the corpus is read: a bad command line is
    // a usage error, whatever state the corpus is in.
    let mut cids: Vec<Cid> = Vec::with_capacity(targets.len());
    for target in targets {
        let Ok(cid) = target.parse() else {
            return PROGRAM.fail(Code::Usage, format!("not a CID: {target}"));
        };
        cids.push(cid);
    }

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };

    let mut any = false;
    for cid in cids {
        let Some(claim) = graph.prose_claim(&cid) else {
            continue;
        };
        for finding in check_in(&graph, claim) {
            any = true;
            println!(
                r#"{{"cid":"{cid}","test":"{}","detail":"{}"}}"#,
                finding.test,
                finding.detail.replace('"', "\\\"")
            );
        }
    }

    if any {
        Code::No.into()
    } else {
        ExitCode::SUCCESS
    }
}

/// 66 when the corpus could not be read, 65 when what was read is wrong.
fn load_code(e: &load::LoadError) -> Code {
    if matches!(e, load::LoadError::Io(_)) {
        Code::NoInput
    } else {
        Code::Data
    }
}
