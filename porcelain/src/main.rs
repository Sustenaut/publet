#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]
//! `pub`: the human-facing command.
//!
//! Local-first by default (R16). Only `pub sync` contacts a peer. Every
//! other command works from the local workspace, or from files named on
//! its command line. `pub read` and `pub why` say in their output that
//! they read locally, and `pub sync` says what its request disclosed. The
//! privacy properties of reading a replica are real, and a reader who does
//! not know which mode they are in cannot know whether they have them.

mod annotate;
mod attest;
mod build;
mod bundle;
mod compose;
mod corpus;
mod document;
mod domain;
mod env;
mod get;
mod make_public;
mod payload;
mod policy;
mod propose;
mod read;
mod relate;
mod render;
mod requirement;
mod revise;
mod sign;
mod why;
mod workspace;

use std::process::ExitCode;

use publet_args::{Cmd, Code, Front, Program};

/// The command line of `pub`: its summary, options, commands and exit codes.
const PROGRAM: Program = Program {
    name: "pub",
    version: env!("CARGO_PKG_VERSION"),
    summary: "pub: the human-facing command for publets. Local-first: only pub sync contacts a peer.",
    usage: &[
        "pub COMMAND [options]",
        "pub COMMAND --help",
        "pub --version",
    ],
    examples: &["pub init", "pub read pub:sha2-256:...", "pub corpus status"],
    options: &[],
    operands: None,
    commands: COMMANDS,
    writes: None,
};

/// Each command reads its own options; `pub COMMAND --help` prints its line here.
const COMMANDS: &[Cmd] = &[
    Cmd {
        name: "init",
        help: "Create a workspace here.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "sync",
        help: "Fetch a domain from a peer by delta.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "read",
        help: "Show an assertion and the scope it was made under: pub read CID.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "why",
        help: "Show a claim's standing and every component of it: pub why CID.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "get",
        help: "The current value of a fact, by its path key: pub get PATH.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "compose",
        help: "Build a claim and add it to the workspace.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "document",
        help: "Build a document ordering references to claims.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "doc",
        help: "Build a document from a JSON manifest: pub doc MANIFEST.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "revise",
        help: "Publish the next version and its supersedes edge: pub revise CID.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "build",
        help: "Compile named publet sources (in a corpus: drafts only): pub build [DIR].",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "publish",
        help: "Sign, export, and record drafts; pin their renderings: pub publish SLUG...|--all [--with=CID...].",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "make-public",
        help: "Publish one signed record whose links are all published: pub make-public CID.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "render",
        help: "Check, then run, the render pipeline a publet names: pub render SLUG|CID.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "corpus",
        help: "A corpus, its parents, its network: pub corpus init|status|upgrade|map|renderings|import.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "delegate",
        help: "Authorize another key to continue this key's lineages: pub delegate --to=KEY.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "env",
        help: "Provision the pinned toolchain a pipeline runs in: pub env build|status|path SLUG.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "myst",
        help: "Write a MyST project for a document: pub myst SLUG|CID.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "bundle",
        help: "Write the reading data a theme turns into pages: pub bundle --out=DIR.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "relate",
        help: "Author a relation between two objects.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "annotate",
        help: "Say something about an object without touching it.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "sign",
        help: "Generate a signing key, rotate it, or sign a stored object.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "key",
        help: "Register a key a KMS holds, succeed the current key, or link a KMS key to it.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "policy",
        help: "Author a policy object and set it as the workspace's.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "propose",
        help: "Report what has moved under objects since their basis: pub propose CID....",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "witness",
        help: "Print a domain's generation and log root, to publish: pub witness DOMAIN.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "require",
        help: "Whether this pub meets a version requirement (0.2.2+): pub require [REQ].",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "domain",
        help: "Author a domain's manifest, snapshot, and genesis generation.",
        options: &[],
        operands: None,
        writes: None,
    },
    Cmd {
        name: "version",
        help: "Show how this pub was built: the release, or the commit of an unreleased build.",
        options: &[],
        operands: None,
        writes: None,
    },
];

#[tokio::main]
async fn main() -> ExitCode {
    publet_args::on_panic(PROGRAM.name);
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // `pub --version` is one line, `pub VERSION`, as every pub* program's is;
    // `pub version` says how this build was made.
    if matches!(argv.first().map(String::as_str), Some("-V" | "--version")) {
        println!("pub {}", short_version());
        return ExitCode::SUCCESS;
    }
    let (command, rest) = match PROGRAM.front(&argv) {
        Ok(Front::Command { name, rest, .. }) => (name, rest),
        Ok(Front::Unknown(word)) => {
            // A project states the pub it needs: a command of a newer release
            // is explained by that first.
            if let Err(message) = requirement::enforce() {
                return PROGRAM.fail(Code::Usage, message);
            }
            return PROGRAM.unknown_command(&word, &requirement::unknown_command(&word));
        }
        Err(code) => return code,
    };

    // A project states the pub it needs; say so before running anything
    // else, so a missing command or a changed format never comes first.
    if !matches!(command, "version" | "require")
        && let Err(message) = requirement::enforce()
    {
        eprintln!("{message}");
        return Code::Usage.into();
    }

    if command == "make-public" {
        return make_public::run(&rest);
    }

    let result = match command {
        "init" => init(&rest),
        "sync" => sync(&rest).await,
        "read" => read::run(&rest),
        "why" => why::run(&rest),
        "get" => get::run(&rest),
        "compose" => compose::run(&rest),
        "document" => document::run(&rest),
        "doc" => document::run_manifest(&rest),
        "revise" => revise::run(&rest),
        "build" => build::run(&rest),
        "publish" => corpus::publish(&rest),
        "render" => render::run(&rest),
        "corpus" => corpus::run(&rest),
        "env" => env::run(&rest),
        "delegate" => corpus::delegate(&rest),
        "myst" => render::run_myst(&rest),
        "bundle" => bundle::run(&rest),
        "version" => {
            print_version();
            return ExitCode::SUCCESS;
        }
        "relate" => relate::run(&rest),
        "annotate" => annotate::run(&rest),
        "sign" => sign::run(&rest),
        "key" => sign::run_key(&rest),
        "policy" => policy::run(&rest),
        "propose" => propose::run(&rest),
        "witness" => witness(&rest),
        "domain" => domain::run(&rest),
        "require" => match requirement::run(&rest) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                return Code::Usage.into();
            }
        },
        other => return PROGRAM.fail(Code::Bug, format!("no handler for {other}")),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            Code::No.into()
        }
    }
}

/// The version in `pub --version`: the release for a clean build at its
/// tag (or one cargo installed from a tag), else the package version with
/// `+unreleased.` and where it was built from, so it never claims a release.
fn short_version() -> String {
    let version = env!("CARGO_PKG_VERSION");
    let describe = env!("PUBLET_DESCRIBE");
    let installed = env!("PUBLET_INSTALLED") == "1"
        && !describe.starts_with('v')
        && !describe.ends_with("-dirty");
    if describe.is_empty() || installed || describe == format!("v{version}") {
        version.to_owned()
    } else {
        let built: String = describe
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' || c == '.' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        format!("{version}+unreleased.{built}")
    }
}

/// `pub X.Y.Z` only for a clean build at that version's release tag (or
/// one with no git to ask); any other build says it is unreleased, so an
/// identity claim stating a release can never be satisfied by it.
fn print_version() {
    let version = env!("CARGO_PKG_VERSION");
    let describe = env!("PUBLET_DESCRIBE");
    // In cargo's checkout of an installed ref there are no tags, only the
    // commit (and never `-dirty`): the version is the release installed.
    let installed = env!("PUBLET_INSTALLED") == "1"
        && !describe.starts_with('v')
        && !describe.ends_with("-dirty");
    if describe.is_empty() || installed || describe == format!("v{version}") {
        println!("pub {version}");
        let package = env!("PUBLET_PACKAGE");
        if !package.is_empty() {
            println!("package  pkg.publet-cli#identity — {package}");
        }
    } else if describe.starts_with('v') {
        let after = describe.split('-').next().unwrap_or(describe);
        println!("pub unreleased build after {after} ({describe})");
    } else {
        println!("pub unreleased build ({describe}; no release precedes it)");
    }
}

fn init(args: &[String]) -> Result<(), String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let ws = workspace::Workspace::create(&here)?;
    let store = ws.store()?;

    // A workspace needs a viewpoint before it can evaluate anything, and a
    // policy with no roots assigns zero weight to everything. So one is
    // written now, seeded with the identity this workspace will author as,
    // and the user is told it is theirs to replace.
    let author = publet_core::Cid::of(
        format!("{}", std::process::id()).as_bytes(),
        publet_core::HashAlg::DEFAULT,
    );
    let policy = compose::default_policy(&author)?;
    let cid = publet_core::Cid::of(&policy, publet_core::HashAlg::DEFAULT);
    store.put(&cid, &policy).map_err(|e| e.to_string())?;
    ws.set("policy", &cid.to_string())?;
    ws.set("author", &author.to_string())?;

    for arg in args {
        if let Some(v) = arg.strip_prefix("--peer=") {
            ws.set("peer", v)?;
        }
    }

    println!(
        "workspace created in {}",
        here.join(workspace::DIR).display()
    );
    println!("policy  {cid}");
    println!("author  {author}");
    println!();
    println!("The policy trusts only this workspace's own key. Everything you");
    println!("evaluate is relative to that, so replace it with roots you have");
    println!("actually chosen (Section 11.9).");
    println!();
    // Section 17 requires these stated in plain language before a first
    // publication, not buried in documentation someone may never read.
    println!("Before you publish anything, three things about this system:");
    println!();
    println!("  Publication is permanent and attributed. Every object you");
    println!("  sign is replicated and designed not to be removable, so your");
    println!("  key accumulates a permanent, machine-readable record of every");
    println!("  claim you make and every judgement you render.");
    println!();
    println!("  There is no erasure. `retracts` withdraws a claim without");
    println!("  deleting it, and nodes are required to keep serving what they");
    println!("  hold. Personal data published here cannot be reliably");
    println!("  recalled -- by you or by anyone.");
    println!();
    println!("  Use separate keys for separate contexts. This workspace holds");
    println!("  one; `pub init` elsewhere makes another. Reusing a single key");
    println!("  across unrelated subjects links them permanently, and no");
    println!("  later decision can unlink them.");
    Ok(())
}

async fn sync(args: &[String]) -> Result<(), String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let ws = workspace::Workspace::open(&here)?;

    let mut peer = ws.get("peer");
    let mut domain = ws.get("domain");
    let mut to: Option<u64> = None;
    let mut proxy = None;
    let mut limits = publet_net::Limits::default();

    for arg in args {
        if let Some(v) = arg.strip_prefix("--peer=") {
            peer = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--domain=") {
            domain = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--to=") {
            to = Some(
                v.parse()
                    .map_err(|_| "--to must be a generation index".to_owned())?,
            );
        } else if let Some(v) = arg.strip_prefix("--proxy=") {
            proxy = Some(v.to_owned());
        } else if let Some(v) = arg.strip_prefix("--max-pack=") {
            limits.pack = v
                .parse()
                .map_err(|_| "--max-pack must be a number of bytes".to_owned())?;
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
    }

    let peer = peer.ok_or("no peer configured; pass --peer=URL")?;
    let domain: publet_core::Cid = domain
        .ok_or("no domain configured; pass --domain=CID")?
        .parse()
        .map_err(|_| "--domain must be a CID".to_owned())?;

    let client = publet_net::Client::with_limits(&peer, proxy.as_deref(), limits)
        .map_err(|e| e.to_string())?;

    let store = ws.store()?;
    let synced = publet_net::sync(&client, &store, &domain, to)
        .await
        .map_err(|e| e.to_string())?;
    for warning in &synced.warnings {
        eprintln!("warning: {warning}");
    }
    ws.set("domain", &domain.to_string())?;

    let from = synced
        .from
        .map_or_else(|| "nothing".to_owned(), |n| format!("generation {n}"));
    println!(
        "synced {} object(s), from {from} to generation {}, {} member(s)",
        synced.stored, synced.to, synced.members
    );
    println!();
    println!("The requests carried this domain and at most two integers. They");
    println!("disclosed nothing about which objects you already hold (Section");
    println!("14.3.2), though the peer now knows you follow this domain.");
    Ok(())
}

fn witness(args: &[String]) -> Result<(), String> {
    let here = std::env::current_dir().map_err(|e| e.to_string())?;
    let ws = workspace::Workspace::open(&here)?;
    let store = ws.store()?;

    let domain: publet_core::Cid = args
        .first()
        .ok_or("a domain CID is required")?
        .parse()
        .map_err(|_| "the argument must be a CID".to_owned())?;

    let members = store
        .members_of(&domain)
        .map_err(|e| e.to_string())?
        .ok_or("that domain is not declared in this workspace")?;
    let root = publet_algorithms::membership::Membership::new(members).root();
    let head = store
        .head_generation(&domain)
        .map_err(|e| e.to_string())?
        .unwrap_or(0);

    println!("domain      {domain}");
    println!("generation  {head}");
    println!("log root    {}", publet_algorithms::log::to_hex(&root));
    println!();
    println!("Publish this as a `witnessed` annotation and compare it with");
    println!("others: a publisher showing different histories to different");
    println!("readers appears as two roots at one generation (Section 14.1.2).");
    Ok(())
}
