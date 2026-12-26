//! Manage a store: add objects, declare sets, collect garbage, scan.
//!
//! These are node-operator actions rather than pipeline filters, so they
//! sit behind subcommands instead of becoming separate binaries.

use std::io::Read as _;
use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Cmd, Code, Operands, Opt, Program};
use publet_core::{Cid, HashAlg, Object, cbor::Value};
use publet_store::Store;

const DOMAIN: Option<Operands> = Some(Operands {
    metavar: "DOMAIN",
    help: "the domain's CID",
    many: false,
});

/// The `--name` option `add` and `generation` take.
const NAME: &[Opt] = &[Opt::value(
    "name",
    "CID",
    "store the object under this name, which its bytes must hash to (default: named by sha2-384, as pub names what it writes)",
)];

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-store",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Manage a store: add objects, declare sets, collect garbage, scan.",
    usage: &["pub-store [--store FILE] COMMAND [ARG]"],
    examples: &[
        "pub-store add < object.cbor",
        "pub-ls --dir corpus | pub-store declare pub:sha2-256:...",
        "pub-store scan",
    ],
    options: &[Opt::value(
        "store",
        "FILE",
        "the store (default objects.redb)",
    )],
    operands: None,
    commands: &[
        Cmd {
            name: "add",
            help: "Read one object on stdin and store it.",
            options: NAME,
            operands: None,
            writes: None,
        },
        Cmd {
            name: "declare",
            help: "Declare a held domain; members as CID lines on stdin, checked against the manifest's snapshot root.",
            options: &[],
            operands: DOMAIN,
            writes: None,
        },
        Cmd {
            name: "gc",
            help: "Discard objects outside every declared set.",
            options: &[],
            operands: None,
            writes: None,
        },
        Cmd {
            name: "scan",
            help: "Re-hash every object and report mismatches.",
            options: &[],
            operands: None,
            writes: None,
        },
        Cmd {
            name: "list",
            help: "Emit every stored identifier.",
            options: &[],
            operands: None,
            writes: None,
        },
        Cmd {
            name: "generation",
            help: "Read a generation record on stdin and index it.",
            options: NAME,
            operands: None,
            writes: None,
        },
        Cmd {
            name: "undeclare",
            help: "Withdraw a declared set, publishing the reduction.",
            options: &[],
            operands: DOMAIN,
            writes: None,
        },
        Cmd {
            name: "archive",
            help: "Timestamp every object held, as an archive must.",
            options: &[],
            operands: Some(Operands {
                metavar: "SERVICE",
                help: "the timestamping service; a timestamp an archive issues to itself establishes nothing",
                many: false,
            }),
            writes: None,
        },
        Cmd {
            name: "audit",
            help: "List objects an archive holds without a timestamp.",
            options: &[],
            operands: None,
            writes: None,
        },
    ],
    writes: None,
};

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let path = PathBuf::from(args.value("store").unwrap_or("objects.redb"));
    let Some(command) = args.command else {
        return PROGRAM.fail(Code::Usage, "name a command");
    };
    let operand = args.operands.first().map(String::as_str);
    let store = match Store::open(&path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{e}");
            return Code::NoInput.into();
        }
    };

    match command {
        "add" => add(&store, args.value("name")),
        "declare" => declare(&store, operand),
        "gc" => match store.collect_garbage() {
            Ok(removed) => {
                for cid in &removed {
                    println!("{cid}");
                }
                eprintln!("collected {}", removed.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                Code::NoInput.into()
            }
        },
        "scan" => match store.scan() {
            Ok(findings) => {
                for f in &findings {
                    println!(
                        r#"{{"stored_as":"{}","actual":"{}"}}"#,
                        f.stored_as, f.actual
                    );
                }
                if findings.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    eprintln!(
                        "{} object(s) no longer match their identifier",
                        findings.len()
                    );
                    Code::No.into()
                }
            }
            Err(e) => {
                eprintln!("{e}");
                Code::NoInput.into()
            }
        },
        "generation" => generation(&store, args.value("name")),
        "undeclare" => undeclare(&store, operand),
        "archive" => archive(&store, operand),
        "audit" => match untimestamped(&store) {
            Ok(missing) => {
                for cid in &missing {
                    println!("{cid}");
                }
                if missing.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    eprintln!(
                        "{} object(s) held without a timestamp; an archive must \
                         timestamp everything it accepts (Section 13.4)",
                        missing.len()
                    );
                    Code::No.into()
                }
            }
            Err(e) => {
                eprintln!("{e}");
                Code::NoInput.into()
            }
        },
        "list" => match store.cids() {
            Ok(cids) => {
                for cid in cids {
                    println!("{cid}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                Code::NoInput.into()
            }
        },
        _ => PROGRAM.fail(Code::Bug, format!("no handler for {command}")),
    }
}

/// Withdraw a declared set, emitting the reduced set first.
///
/// The reduced declaration is printed before anything stops being served,
/// so a peer reading it can acquire the difference rather than finding out
/// when a request fails.
fn undeclare(store: &Store, domain: Option<&str>) -> ExitCode {
    let Some(domain) = domain else {
        eprintln!("usage: pub-store undeclare DOMAIN");
        return Code::Usage.into();
    };
    let Ok(cid) = domain.parse::<Cid>() else {
        eprintln!("not a CID: {domain}");
        return Code::Usage.into();
    };
    match store.undeclare(&cid) {
        Ok(true) => match store.declared() {
            Ok(remaining) => {
                for d in &remaining {
                    println!("{d}");
                }
                eprintln!(
                    "withdrew {cid}; the reduced set is above, published before \
                     service stops so peers can acquire the difference"
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("{e}");
                Code::NoInput.into()
            }
        },
        Ok(false) => {
            eprintln!("not declared: {cid}");
            Code::No.into()
        }
        Err(e) => {
            eprintln!("{e}");
            Code::NoInput.into()
        }
    }
}

/// Objects held with no timestamp from either source.
///
/// Two things can cover an object. The store's own table records that this
/// node stamped it, and a held `timestamped` annotation records that a
/// service asserted it existed at a time (Section 10.5). Only the second
/// travels: a timestamp in a node's database does not sync, cannot be
/// checked by anyone else, and is gone when a replica is rebuilt. So the
/// annotation counts wherever it is present, and the table is the weaker
/// fallback rather than the definition.
fn untimestamped(store: &Store) -> Result<Vec<String>, publet_store::StoreError> {
    let mut covered = std::collections::BTreeSet::new();
    for cid_text in store.cids()? {
        let Ok(cid) = cid_text.parse::<Cid>() else {
            continue;
        };
        let Ok(Some(bytes)) = store.get(&cid) else {
            continue;
        };
        let Ok(parsed) = Object::parse(&bytes) else {
            continue;
        };
        let object = parsed.peek();
        if object.kind() != "claim.annotation" {
            continue;
        }
        let body = object.body();
        if body.get("kind").and_then(Value::as_text) != Some("timestamped") {
            continue;
        }
        // A timestamp naming no service establishes nothing: what makes it
        // evidence is that an independent party asserted it.
        if body
            .get("value")
            .and_then(|v| v.get("service"))
            .and_then(Value::as_text)
            .is_none()
        {
            continue;
        }
        if let Some(target) = body.get("target").and_then(Value::as_text) {
            covered.insert(target.to_owned());
        }
        // A timestamp annotation needs no timestamp of its own. Requiring
        // one would demand a second annotation to cover it, and a third to
        // cover that: the regress has no fixpoint. It is also unnecessary,
        // because the annotation already carries the service and instant
        // that make it evidence -- it is the attestation, not a thing
        // awaiting one.
        covered.insert(cid_text.clone());
    }

    Ok(store
        .untimestamped()?
        .into_iter()
        .filter(|cid| !covered.contains(cid))
        .collect())
}

/// Timestamp everything held, as an archive must.
///
/// The attestation is supplied by the caller, because a timestamp an
/// archive issued to itself establishes nothing: what makes it evidence is
/// that an independent service asserted the object existed at a time.
fn archive(store: &Store, service: Option<&str>) -> ExitCode {
    let Some(service) = service else {
        eprintln!("usage: pub-store archive SERVICE");
        eprintln!("  SERVICE identifies the timestamping service; a timestamp");
        eprintln!("  an archive issues to itself establishes nothing");
        return Code::Usage.into();
    };
    let missing = match untimestamped(store) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return Code::NoInput.into();
        }
    };
    let mut stamped = 0usize;
    for cid_text in &missing {
        let Ok(cid) = cid_text.parse::<Cid>() else {
            continue;
        };
        if let Err(e) = store.timestamp(&cid, service) {
            eprintln!("{e}");
            return Code::NoInput.into();
        }
        stamped += 1;
    }
    eprintln!("timestamped {stamped} object(s) via {service}");
    ExitCode::SUCCESS
}

/// The name an object read on stdin is stored under: the one the caller
/// already has, which its bytes must hash to, or else the one pub would
/// give it (sha2-384). An object fetched by its `pub:sha2-384:` name and
/// added again is then held once, under that name (publet#184).
fn name_of(bytes: &[u8], name: Option<&str>) -> Result<Cid, String> {
    let Some(name) = name else {
        return Ok(Cid::of(bytes, HashAlg::DEFAULT));
    };
    let cid: Cid = name.parse().map_err(|e| format!("--name={name}: {e}"))?;
    if Cid::of(bytes, cid.alg()) != cid {
        return Err(format!(
            "the bytes on stdin do not hash to {cid}; nothing was stored"
        ));
    }
    Ok(cid)
}

fn add(store: &Store, name: Option<&str>) -> ExitCode {
    let mut bytes = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut bytes) {
        eprintln!("cannot read stdin: {e}");
        return Code::NoInput.into();
    }
    let cid = match name_of(&bytes, name) {
        Ok(cid) => cid,
        Err(e) => {
            eprintln!("{e}");
            return Code::Data.into();
        }
    };
    match store.put(&cid, &bytes) {
        Ok(()) => {
            println!("{cid}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            Code::No.into()
        }
    }
}

/// Index a generation record, taking its domain and index from the record
/// itself rather than from arguments that could disagree with it.
fn generation(store: &Store, name: Option<&str>) -> ExitCode {
    let mut bytes = Vec::new();
    if let Err(e) = std::io::stdin().read_to_end(&mut bytes) {
        eprintln!("cannot read stdin: {e}");
        return Code::NoInput.into();
    }
    let cid = match name_of(&bytes, name) {
        Ok(cid) => cid,
        Err(e) => {
            eprintln!("{e}");
            return Code::Data.into();
        }
    };
    let parsed = match Object::parse(&bytes).and_then(|o| o.verify(&cid)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    };
    let record = match publet_domain::Generation::from_object(parsed.object()) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    };
    if let Err(e) = store.put(&cid, &bytes) {
        eprintln!("{e}");
        return Code::No.into();
    }
    match store.put_generation(&record.domain, record.index, &bytes) {
        Ok(()) => {
            eprintln!("indexed generation {} of {}", record.index, record.domain);
            println!("{cid}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            Code::NoInput.into()
        }
    }
}

fn declare(store: &Store, domain: Option<&str>) -> ExitCode {
    let Some(domain) = domain else {
        return PROGRAM.fail(Code::Usage, "name the DOMAIN");
    };
    let Ok(cid) = domain.parse::<Cid>() else {
        eprintln!("not a CID: {domain}");
        return Code::Usage.into();
    };
    let mut input = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut input) {
        eprintln!("cannot read stdin: {e}");
        return Code::NoInput.into();
    }
    let members: Vec<String> = input
        .lines()
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect();
    match store.declare(&cid, &members) {
        Ok(()) => {
            eprintln!("declared {cid} with {} member(s)", members.len());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            // A refused declaration is a protocol violation, not an I/O
            // failure: the manifest is absent or the members do not match it.
            Code::No.into()
        }
    }
}
