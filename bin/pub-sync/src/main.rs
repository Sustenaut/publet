//! Synchronize a domain from a peer by delta (Section 14.3.1).
//!
//! The requests carry a domain identifier and at most two generation indices:
//! none on first acquisition, which takes in the whole domain. They
//! disclose nothing about which objects the caller already holds, because
//! Section 14.3.2 forbids that and because partial holdings fingerprint what
//! a reader has been working with.
//!
//! Nothing is stored until what arrived, with what is held, is known to be the
//! domain: giving the membership root each record declares, with every member
//! there and nothing else (`publet_net::sync`). A record that the domain's
//! manifest does not cover is refused unless the author of the manifest signed
//! it or a later one. An unsigned record that is taken in is a warning.
//!
//! With `--declare` the replica is declared too, so a node over the store
//! serves the domain and says that it does (Section 13.2).

use std::process::ExitCode;

use publet_args::{Code, Operands, Opt, Program};
use publet_core::Cid;
use publet_net::{Client, Limits, SyncError};
use publet_store::Store;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-sync",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Synchronize a domain from a peer by delta (Section 14.3.1).",
    usage: &[
        "pub-sync --peer URL --domain CID [--to N] [--store FILE] [--proxy URL]",
        "         [--max-pack BYTES] [--declare]",
    ],
    examples: &["pub-sync --peer https://peer.example --domain pub:sha2-256:..."],
    options: &[
        Opt::value("peer", "URL", "the peer to fetch from (required)"),
        Opt::value(
            "domain",
            "CID",
            "the domain to synchronize (required; or give it as the operand)",
        ),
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
        Opt::value(
            "max-pack",
            "BYTES",
            "the most to take in one answer (default 268435456)",
        ),
        Opt::flag(
            "declare",
            "declare the domain, so that pub-serve on this store serves it",
        ),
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
    let to: Option<u64> = match args.value("to").map(str::parse) {
        None => None,
        Some(Ok(n)) => Some(n),
        Some(Err(_)) => return PROGRAM.fail(Code::Usage, "--to must be a generation index"),
    };
    let mut limits = Limits::default();
    match args.value("max-pack").map(str::parse) {
        None => {}
        Some(Ok(bytes)) => limits.pack = bytes,
        Some(Err(_)) => return PROGRAM.fail(Code::Usage, "--max-pack must be a number of bytes"),
    }
    let (Some(peer), Some(domain)) = (peer, domain) else {
        eprintln!("--peer and --domain are required");
        return Code::Usage.into();
    };
    let Ok(domain) = domain.parse::<Cid>() else {
        eprintln!("--domain must be a CID");
        return Code::Usage.into();
    };

    let client = match Client::with_limits(&peer, proxy.as_deref(), limits) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            return Code::Unavailable.into();
        }
    };

    let store = match Store::open(&store_path) {
        Ok(s) => s,
        Err(e) => return PROGRAM.fail(Code::NoInput, e),
    };
    let synced = match publet_net::sync(&client, &store, &domain, to).await {
        Ok(synced) => synced,
        Err(e) => {
            eprintln!("{e}");
            return match e {
                SyncError::Client(_) => Code::Unavailable.into(),
                _ => Code::No.into(),
            };
        }
    };
    for warning in &synced.warnings {
        eprintln!("warning: {warning}");
    }
    if args.flag("declare")
        && let Err(e) = publet_net::declare(&store, &domain)
    {
        return PROGRAM.fail(Code::No, format!("synchronized, and not declared: {e}"));
    }
    let from = synced
        .from
        .map_or_else(|| "null".to_owned(), |n| n.to_string());
    println!(
        r#"{{"domain":"{domain}","from":{from},"to":{},"members":{},"stored":{}}}"#,
        synced.to, synced.members, synced.stored
    );
    ExitCode::SUCCESS
}
