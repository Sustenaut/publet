//! List identifiers in a store, optionally filtered by type and class.
//!
//! Emits CID lines, the default stream format, so the output pipes into
//! every other plumbing command.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Opt, Program};
use publet_core::Cid;
use publet_graph::{Class, load};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-ls",
    version: env!("CARGO_PKG_VERSION"),
    summary: "List identifiers in a corpus, optionally filtered by type, class and author.",
    usage: &["pub-ls [--dir DIR] [--type KIND] [--class CLASS] [--author CID] [--forks]"],
    examples: &[
        "pub-ls --dir corpus",
        "pub-ls --dir corpus --type claim --class definitional",
    ],
    options: &[
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
        Opt::value("type", "KIND", "only objects of this kind"),
        Opt::value("class", "CLASS", "only claims of this class"),
        Opt::value("author", "CID", "only objects by this author"),
        Opt::flag("forks", "report undeclared forks instead, as JSON lines"),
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
    let dir = PathBuf::from(args.value("dir").unwrap_or("."));
    let want_type = args.value("type").map(str::to_owned);
    let want_author: Option<Cid> = match args.value("author") {
        None => None,
        Some(v) => match v.parse() {
            Ok(cid) => Some(cid),
            Err(_) => return PROGRAM.fail(Code::Usage, format!("not a CID: {v}")),
        },
    };
    let want_class = match args.value("class") {
        None => None,
        Some(v) => match Class::from_id(v) {
            Some(c) => Some(c),
            None => return PROGRAM.fail(Code::Usage, format!("unknown claim class: {v}")),
        },
    };

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };

    if args.flag("forks") {
        // Overlap is a signal, not a verdict: two documents on one subject
        // will cite the same claims. The threshold is high and the result
        // is reported rather than enforced.
        for (left, right, percent) in graph.undeclared_forks(75) {
            println!(r#"{{"left":"{left}","right":"{right}","shared_percent":{percent}}}"#);
        }
        return ExitCode::SUCCESS;
    }

    for cid_text in graph.cids() {
        let Ok(cid) = cid_text.parse() else { continue };
        if let Some(kind) = &want_type
            && graph.object(&cid).is_none_or(|o| o.kind() != kind)
        {
            continue;
        }
        if let Some(author) = &want_author
            && graph.object(&cid).is_none_or(|o| o.author() != author)
        {
            continue;
        }
        if let Some(class) = want_class
            && graph.prose_claim(&cid).is_none_or(|p| p.class() != class)
        {
            continue;
        }
        println!("{cid_text}");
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
