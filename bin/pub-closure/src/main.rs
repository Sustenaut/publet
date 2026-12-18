//! Emit a claim's transitive `depends` closure (Section 5.4).
//!
//! Exits 1 if the closure contains a cycle, which the specification
//! forbids: an assertion whose terms presuppose each other is not
//! interpretable.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_graph::load;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-closure",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Emit a claim's transitive depends closure (Section 5.4).",
    usage: &["pub-closure [--dir DIR] CID"],
    examples: &["pub-closure --dir corpus pub:sha2-256:..."],
    options: &[Opt::value("dir", "DIR", "the corpus directory (default .)")],
    operands: Some(Operands {
        metavar: "CID",
        help: "the claim",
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

    match graph.depends_closure(&cid) {
        Ok(members) => {
            for member in members {
                println!("{member}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => PROGRAM.fail(Code::No, e),
    }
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
