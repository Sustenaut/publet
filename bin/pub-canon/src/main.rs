//! Validate canonical CBOR.
//!
//! Reads bytes on stdin. On success writes them to stdout unchanged and
//! exits 0. On failure writes nothing to stdout, names the violated rule on
//! stderr, and exits 1 -- Section 4.1 requires rejecting rather than
//! repairing, so there is deliberately no flag that makes this normalize.

use std::io::{Read as _, Write as _};
use std::process::ExitCode;

use publet_args::{Code, Opt, Program};

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-canon",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Validate canonical CBOR: echo it on success, name the violated rule on failure.",
    usage: &["pub-canon [--format text|json] < object.cbor"],
    examples: &[
        "pub-canon < object.cbor > checked.cbor",
        "pub-canon --format json < object.cbor",
    ],
    options: &[Opt::value(
        "format",
        "FORMAT",
        "how to report a violation on stderr: text (default) or json",
    )],
    operands: None,
    commands: &[],
    writes: None,
};

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let json = match args.value("format") {
        None | Some("text") => false,
        Some("json") => true,
        Some(other) => {
            return PROGRAM.fail(
                Code::Usage,
                format!("--format is text or json, not {other}"),
            );
        }
    };

    let mut input = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut input) {
        return PROGRAM.fail(Code::NoInput, format!("cannot read stdin: {e}"));
    }

    match publet_core::cbor::decode(&input) {
        Ok(_) => {
            if let Err(e) = std::io::stdout().write_all(&input) {
                return PROGRAM.fail(Code::Unavailable, format!("cannot write stdout: {e}"));
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            if json {
                // Hand-built so the tool has no serialization dependency;
                // the fields here are what the conformance scenarios read.
                eprintln!(
                    "{{\"ok\":false,\"rule\":\"{}\",\"detail\":\"{}\"}}",
                    escape(err.rule()),
                    escape(&err.to_string())
                );
            } else {
                eprintln!("rule: {}", err.rule());
                eprintln!("{err}");
            }
            Code::No.into()
        }
    }
}

fn escape(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '"' => vec!['\\', '"'],
            '\\' => vec!['\\', '\\'],
            '\n' => vec!['\\', 'n'],
            c => vec![c],
        })
        .collect()
}
