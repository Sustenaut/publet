//! Synchronize a domain from a peer by delta (Section 14.3.1).
//!
//! The request carries a domain identifier and two generation indices. It
//! discloses nothing about which objects the caller already holds, because
//! Section 14.3.2 forbids that and because partial holdings fingerprint what
//! a reader has been working with.
//!
//! Each object is stored under the identifier of the bytes received. A peer
//! serving altered bytes cannot pass them off as the object they alter:
//! they have an identifier of their own. Nothing is stored until the
//! records received, with those already held, are signed by the domain's
//! publisher (Section 14.1.1). This command does not check the objects
//! received against the domain's generation records.

use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_core::{Cid, HashAlg};
use publet_net::Client;
use publet_store::Store;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-sync",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Synchronize a domain from a peer by delta (Section 14.3.1).",
    usage: &["pub-sync --peer URL --domain CID [--from N] [--to N] [--store FILE] [--proxy URL]"],
    examples: &["pub-sync --peer https://peer.example --domain pub:sha2-256:..."],
    options: &[
        Opt::value("peer", "URL", "the peer to fetch from (required)"),
        Opt::value(
            "domain",
            "CID",
            "the domain to synchronize (required; or give it as the operand)",
        ),
        Opt::value("from", "N", "the generation held already (default 0)"),
        Opt::value(
            "to",
            "N",
            "the generation to reach (default the peer's latest)",
        ),
        Opt::value(
            "store",
            "FILE",
            "the store to write to (default objects.redb)",
        ),
        Opt::value("proxy", "URL", "reach the peer through this proxy"),
    ],
    operands: Some(Operands {
        metavar: "CID",
        help: "the domain, instead of --domain",
        many: false,
    }),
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
    let peer = args.value("peer").map(str::to_owned);
    let proxy = args.value("proxy").map(str::to_owned);
    let domain = args
        .operands
        .first()
        .cloned()
        .or_else(|| args.value("domain").map(str::to_owned));
    let from: u64 = match args.value("from").map(str::parse) {
        None => 0,
        Some(Ok(n)) => n,
        Some(Err(_)) => return PROGRAM.fail(Code::Usage, "--from must be a generation index"),
    };
    let to: Option<u64> = match args.value("to").map(str::parse) {
        None => None,
        Some(Ok(n)) => Some(n),
        Some(Err(_)) => return PROGRAM.fail(Code::Usage, "--to must be a generation index"),
    };
    let (Some(peer), Some(domain)) = (peer, domain) else {
        eprintln!("--peer and --domain are required");
        return Code::Usage.into();
    };
    let Ok(domain) = domain.parse::<Cid>() else {
        eprintln!("--domain must be a CID");
        return Code::Usage.into();
    };

    let client = match proxy {
        Some(p) => Client::with_proxy(&peer, &p),
        None => Client::new(&peer),
    };
    let client = match client {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return Code::Unavailable.into();
        }
    };

    let to = match to {
        Some(n) => n,
        None => match client.checkpoints(&domain).await {
            Ok(points) => points.iter().copied().max().map_or(from, |m| m + 1),
            Err(e) => {
                eprintln!("{e}");
                return Code::Unavailable.into();
            }
        },
    };

    let objects = match client.delta(&domain, from, to).await {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return Code::Unavailable.into();
        }
    };

    let store = match Store::open(&store_path) {
        Ok(s) => s,
        Err(e) => return PROGRAM.fail(Code::NoInput, e),
    };

    if let Err(e) = check_records(&store, &objects, &domain) {
        eprintln!("{e}");
        return Code::No.into();
    }

    let mut stored = 0usize;
    for bytes in objects {
        let cid = Cid::of(&bytes, HashAlg::Sha2_256);
        match store.put(&cid, &bytes) {
            Ok(()) => stored += 1,
            Err(e) => {
                eprintln!("{e}");
                return Code::No.into();
            }
        }
    }

    println!(r#"{{"domain":"{domain}","from":{from},"to":{to},"stored":{stored}}}"#);
    ExitCode::SUCCESS
}

/// Section 14.1.1: check the records received, with the records, signatures
/// and keys already held, since the rule on unsigned records looks at the
/// domain's history. Prints a warning for each unsigned record accepted.
fn check_records(store: &Store, objects: &[Vec<u8>], domain: &Cid) -> Result<(), String> {
    let mut held: Vec<(Cid, Vec<u8>)> = objects
        .iter()
        .map(|bytes| (Cid::of(bytes, HashAlg::Sha2_256), bytes.clone()))
        .collect();
    for text in store.cids().map_err(|e| e.to_string())? {
        if let Ok(cid) = text.parse::<Cid>()
            && let Ok(Some(bytes)) = store.get(&cid)
        {
            held.push((cid, bytes));
        }
    }
    let graph = publet_domain::signature_graph(&held);
    let chain = publet_domain::records_of(&held, domain);
    let warnings = publet_domain::check_records(&graph, &chain)
        .map_err(|e| format!("refused, so nothing was stored: {e}"))?;
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
    Ok(())
}
