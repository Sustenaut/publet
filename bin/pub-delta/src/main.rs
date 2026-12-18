//! Apply generation records to a membership and verify the result.
//!
//! The verification is the point. After applying a delta the client
//! recomputes the membership root and compares it to what the final
//! generation declares, so a delta that adds, omits, or substitutes
//! anything is refused without the serving peer being trusted. Before that,
//! each record's signature is checked against its author's key, found among
//! the objects in the directory (Section 14.1.1).

use std::path::PathBuf;
use std::process::ExitCode;

use publet_algorithms::membership::Membership;
use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg, Object};
use publet_domain::Generation;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-delta",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Apply generation records to a membership and verify the result.",
    usage: &["pub-delta [--dir DIR] [--from N] [--member CID]..."],
    examples: &[
        "pub-delta --dir generations",
        "pub-delta --dir generations --from 3 --member pub:sha2-256:...",
    ],
    options: &[
        Opt::value(
            "dir",
            "DIR",
            "the directory of generation records (default .)",
        ),
        Opt::value(
            "from",
            "N",
            "the generation the starting membership is at (default 0)",
        ),
        Opt::value("member", "CID", "a member of the starting membership").many(),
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
    let from: u64 = match args.value("from").map(str::parse) {
        None => 0,
        Some(Ok(n)) => n,
        Some(Err(_)) => return PROGRAM.fail(Code::Usage, "--from must be a generation index"),
    };
    let start: Vec<String> = args
        .values("member")
        .into_iter()
        .map(str::to_owned)
        .collect();
    let mut records = Vec::new();
    let mut held: Vec<(Cid, Vec<u8>)> = Vec::new();
    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("cannot read {}: {e}", dir.display());
            return Code::NoInput.into();
        }
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "cbor"))
        .collect();
    paths.sort();

    for path in paths {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let cid = Cid::of(&bytes, HashAlg::Sha2_256);
        let Ok(parsed) = Object::parse(&bytes) else {
            continue;
        };
        let Ok(verified) = parsed.verify(&cid) else {
            continue;
        };
        let generation = (verified.object().kind() == "generation")
            .then(|| Generation::from_object(verified.object()));
        held.push((cid.clone(), bytes));
        match generation {
            None => {}
            Some(Ok(g)) => records.push((g, cid)),
            Some(Err(e)) => {
                eprintln!("{e}");
                return Code::No.into();
            }
        }
    }

    records.sort_by_key(|(g, _)| g.index);
    let graph = publet_domain::signature_graph(&held);
    let chain: Vec<Cid> = records.iter().map(|(_, cid)| cid.clone()).collect();
    match publet_domain::check_records(&graph, &chain) {
        Ok(warnings) => {
            for warning in warnings {
                eprintln!("warning: {warning}");
            }
        }
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    }
    let records: Vec<Generation> = records.into_iter().map(|(g, _)| g).collect();
    if records.is_empty() {
        eprintln!("no generation records found in {}", dir.display());
        return Code::No.into();
    }

    let membership = Membership::new(start);
    match publet_domain::apply(&membership, from, &records) {
        Ok(result) => {
            println!(
                r#"{{"generations":{},"members":{},"root":"{}"}}"#,
                records.len(),
                result.len(),
                publet_algorithms::log::to_hex(&result.root())
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            Code::No.into()
        }
    }
}
