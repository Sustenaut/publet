//! Emit objects by identifier, reading identifiers from arguments or stdin.
//!
//! Reads CID lines, the default stream format, so it sits at the end of a
//! pipeline that selected what to fetch. Bytes are verified against the
//! identifier before they are emitted: a store that returned the wrong
//! object would otherwise be indistinguishable from one that returned the
//! right one.

use std::io::{BufRead as _, IsTerminal as _, Write as _};
use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_core::Cid;
use publet_store::Store;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-cat",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Emit objects by identifier, reading identifiers from arguments or stdin.",
    usage: &[
        "pub-cat [--store FILE] [CID...]",
        "pub-cat [--store FILE] < cids",
    ],
    examples: &[
        "pub-cat pub:sha2-256:... > object.cbor",
        "pub-ls --dir corpus | pub-cat --store objects.redb",
    ],
    options: &[Opt::value(
        "store",
        "FILE",
        "the store to read (default objects.redb)",
    )],
    operands: Some(Operands {
        metavar: "CID",
        help: "an object to emit; read from stdin when none is given",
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
    let path = PathBuf::from(args.value("store").unwrap_or("objects.redb"));

    // Every target is a CID before the store is opened: a bad command line
    // is a usage error, whatever state the store is in.
    let mut cids: Vec<Cid> = Vec::new();
    for target in targets(&args.operands) {
        let Ok(cid) = target.parse::<Cid>() else {
            return PROGRAM.fail(Code::Usage, format!("not a CID: {target}"));
        };
        cids.push(cid);
    }

    let store = match Store::open(&path) {
        Ok(s) => s,
        Err(e) => return PROGRAM.fail(Code::NoInput, e),
    };

    let mut out = std::io::stdout().lock();
    for cid in cids {
        match store.get(&cid) {
            Ok(Some(bytes)) => {
                // Re-verify on the way out. The store checks on write, but
                // a caller holding these bytes has no other assurance.
                if !cid.verifies(&bytes) {
                    return PROGRAM.fail(
                        Code::No,
                        format!("{cid}: stored bytes no longer match their identifier"),
                    );
                }
                if let Err(e) = out.write_all(&bytes) {
                    return PROGRAM.fail(Code::Unavailable, format!("cannot write stdout: {e}"));
                }
            }
            Ok(None) => return PROGRAM.fail(Code::NoInput, format!("not in the store: {cid}")),
            Err(e) => return PROGRAM.fail(Code::NoInput, e),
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
