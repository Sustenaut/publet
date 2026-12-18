//! Report how claims presuppose a term differently (Section 9.2).
//!
//! Two identifiers give the pairwise answer: a term, two definitions, and
//! which of the two outcomes it is. The distinction matters because the
//! remedies differ -- divergence calls for two scoped claims, staleness
//! for superseding against the head.
//!
//! Three or more give the partition instead. A corpus drawn from several
//! sources does not ask whether two of them differ; it asks how all of
//! them divide on a term and which one stands alone. Pairwise comparison
//! answers that in six runs and no aggregate, so it is a different
//! question rather than more of the same one.
//!
//! Emits JSON Lines either way.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_core::Cid;
use publet_graph::{compare, load, partition};

/// Terms come from claim content and may carry quotes.
fn escape(term: &str) -> String {
    term.replace('\\', "\\\\").replace('"', "\\\"")
}

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-divergence",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Report how claims presuppose a term differently (Section 9.2).",
    usage: &[
        "pub-divergence [--dir DIR] [--trust-none] CID CID",
        "pub-divergence [--dir DIR] CID CID CID...",
    ],
    examples: &["pub-divergence --dir corpus pub:sha2-256:... pub:sha2-256:..."],
    options: &[
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
        Opt::flag("trust-none", "trust no signer when comparing two lineages"),
    ],
    operands: Some(Operands {
        metavar: "CID",
        help: "a claim; two or more",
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
    let trust_all = !args.flag("trust-none");
    let cids = args.operands.clone();
    if cids.len() < 2 {
        eprintln!("at least two CIDs are required");
        return Code::Usage.into();
    }
    let mut parsed: Vec<Cid> = Vec::new();
    for text in &cids {
        let Ok(cid) = text.parse::<Cid>() else {
            eprintln!("not a CID: {text}");
            return Code::Usage.into();
        };
        parsed.push(cid);
    }

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };
    for cid in &parsed {
        if graph.object(cid).is_none() {
            eprintln!("not in the graph: {cid}");
            return Code::NoInput.into();
        }
    }

    // Two is the pairwise question; more is the partition. The divergent
    // and stale outcomes are a comparison of two lineages and have no
    // N-way reading, so they are not reported for more than two.
    if let [left, right] = parsed.as_slice() {
        let trusted = move |_: &Cid| trust_all;
        let result = match compare(&graph, left, right, &trusted) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{e}");
                return Code::No.into();
            }
        };
        for (kind, conflicts) in [("divergent", &result.divergent), ("stale", &result.stale)] {
            for c in conflicts {
                println!(
                    r#"{{"finding":"{kind}","term":"{}","left":"{}","right":"{}"}}"#,
                    escape(&c.term),
                    c.left,
                    c.right
                );
            }
        }
        return ExitCode::SUCCESS;
    }

    let partitions = match partition(&graph, &parsed) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    };
    for term in partitions {
        let groups: Vec<String> = term
            .groups
            .iter()
            .map(|(definition, members)| {
                let held: Vec<String> = members.iter().map(|m| format!(r#""{m}""#)).collect();
                format!(
                    r#"{{"definition":"{definition}","claims":[{}]}}"#,
                    held.join(",")
                )
            })
            .collect();
        println!(
            r#"{{"finding":"partition","term":"{}","groups":[{}]}}"#,
            escape(&term.term),
            groups.join(",")
        );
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
