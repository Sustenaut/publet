//! Serve a store over the retrieval interface (Section 14.4).
//!
//! Within a declared set, service is unconditional and content-blind: there
//! is no flag that filters by subject, author, or jurisdiction, because
//! Section 13.2 does not permit one.

use std::process::ExitCode;
use std::sync::Arc;

use publet_args::{Code, Opt, Program};
use publet_net::{Node, router};
use publet_store::Store;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-serve",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Serve a store over the retrieval interface (Section 14.4).",
    usage: &["pub-serve [--store FILE] [--bind ADDR]"],
    examples: &[
        "pub-serve",
        "pub-serve --store objects.redb --bind 0.0.0.0:8787",
    ],
    options: &[
        Opt::value("store", "FILE", "the store to serve (default objects.redb)"),
        Opt::value(
            "bind",
            "ADDR",
            "the address to listen on (default 127.0.0.1:8787)",
        ),
    ],
    operands: None,
    commands: &[],
    writes: None,
};

#[tokio::main]
async fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let store_path = std::path::PathBuf::from(args.value("store").unwrap_or("objects.redb"));
    let bind = args.value("bind").unwrap_or("127.0.0.1:8787").to_owned();

    let store = match Store::open(&store_path) {
        Ok(s) => Arc::new(s),
        Err(e) => return PROGRAM.fail(Code::NoInput, e),
    };

    let listener = match tokio::net::TcpListener::bind(&bind).await {
        Ok(l) => l,
        Err(e) => return PROGRAM.fail(Code::Unavailable, format!("cannot bind {bind}: {e}")),
    };
    match listener.local_addr() {
        Ok(addr) => eprintln!("serving {} on http://{addr}", store_path.display()),
        Err(e) => eprintln!("bound, but the address is unknown: {e}"),
    }

    if let Err(e) = axum::serve(listener, router(Node::new(store))).await {
        return PROGRAM.fail(Code::Unavailable, format!("server stopped: {e}"));
    }
    ExitCode::SUCCESS
}
