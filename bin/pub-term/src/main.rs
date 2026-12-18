//! Resolve a term to the claims defining it (Section 9.1).
//!
//! There is no namespace and no registry. A term is whatever some
//! `definitional` claim says it is, several claims may say different
//! things, and choosing between them belongs to a viewpoint rather than to
//! a lookup. So this reports every definition it finds and never one.
//!
//! It also reports whether a term is contested, because that is the fact
//! that changes what an author should do next: a contested term used
//! without being declared in `depends` draws a lint finding, and knowing
//! which terms are contested is how an author avoids collecting them.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_graph::{RelationKind, load};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-term",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Resolve a term to the claims defining it (Section 9.1).",
    usage: &[
        "pub-term [--dir DIR] TERM...",
        "pub-term [--dir DIR] --list",
    ],
    examples: &[
        "pub-term --dir corpus emission",
        "pub-term --dir corpus --list",
    ],
    options: &[
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
        Opt::flag("list", "list every defined term"),
    ],
    operands: Some(Operands {
        metavar: "TERM",
        help: "a term to resolve",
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
    let list = args.flag("list");
    let wanted: Vec<String> = args.operands.iter().map(|t| t.to_lowercase()).collect();

    if !list && wanted.is_empty() {
        return PROGRAM.fail(Code::Usage, "name a TERM, or give --list");
    }

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };

    let mut found = 0usize;
    for (term, cid) in graph.terms() {
        if !list && !wanted.contains(&term) {
            continue;
        }
        found += 1;
        let contested = !graph.incoming(RelationKind::Disputes, &cid).is_empty();
        println!(
            r#"{{"term":"{}","cid":"{cid}","contested":{contested}}}"#,
            escape(&term)
        );
    }

    if found == 0 && !list {
        // Nobody has defined the term here yet: what was asked for is not
        // there, which is 66 in the table.
        return PROGRAM.fail(
            Code::NoInput,
            format!("no definition here for: {}", wanted.join(", ")),
        );
    }
    ExitCode::SUCCESS
}

/// Terms come from claim content and may carry quotes.
fn escape(term: &str) -> String {
    term.replace('\\', "\\\\").replace('"', "\\\"")
}

/// 66 when the corpus could not be read, 65 when what was read is wrong.
fn load_code(e: &load::LoadError) -> Code {
    if matches!(e, load::LoadError::Io(_)) {
        Code::NoInput
    } else {
        Code::Data
    }
}
