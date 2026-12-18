//! Emit identifiers related to a target by a named relation kind.
//!
//! `--in` gives the reverse-edge query, which content addressing alone
//! cannot answer and which is complete here only because the caller holds
//! the whole graph.

use std::io::{BufRead as _, IsTerminal as _};
use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_core::Cid;
use publet_graph::{RelationKind, load};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-edges",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Emit identifiers related to a target by a named relation kind.",
    usage: &["pub-edges --kind KIND [--in | --out] [--dir DIR] [CID...]"],
    examples: &[
        "pub-edges --kind depends --dir corpus pub:sha2-256:...",
        "pub-edges --kind disputes --in --dir corpus pub:sha2-256:...",
    ],
    options: &[
        Opt::value("kind", "KIND", "the relation kind (required)"),
        Opt::flag("in", "follow edges into the target"),
        Opt::flag("out", "follow edges out of the target (the default)"),
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
    ],
    operands: Some(Operands {
        metavar: "CID",
        help: "a target; read from stdin when none is given",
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
    let Some(kind_id) = args.value("kind") else {
        return PROGRAM.fail(Code::Usage, "--kind is required");
    };
    let Some(kind) = RelationKind::from_id(kind_id) else {
        return PROGRAM.fail(Code::Usage, format!("unknown relation kind: {kind_id}"));
    };
    // The last of --in and --out wins, as before.
    let incoming = args
        .given()
        .iter()
        .rev()
        .find_map(|(k, _)| match *k {
            "in" => Some(true),
            "out" => Some(false),
            _ => None,
        })
        .unwrap_or(false);

    let mut cids: Vec<Cid> = Vec::new();
    for target in targets(&args.operands) {
        let Ok(cid) = target.parse() else {
            return PROGRAM.fail(Code::Usage, format!("not a CID: {target}"));
        };
        cids.push(cid);
    }

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };

    for cid in cids {
        let related = if incoming {
            graph.incoming(kind, &cid)
        } else {
            graph.out(kind, &cid)
        };
        for r in related {
            println!("{r}");
        }
    }
    ExitCode::SUCCESS
}

/// The operands, or CID lines on stdin when there are none.
fn targets(operands: &[String]) -> Vec<String> {
    let mut targets = operands.to_vec();
    if targets.is_empty() && !std::io::stdin().is_terminal() {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                targets.push(trimmed.to_owned());
            }
        }
    }
    targets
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
