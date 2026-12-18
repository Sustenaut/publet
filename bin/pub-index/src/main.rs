//! Resolve a subject under a declared policy (Section 13.3).
//!
//! Every result carries the policy identifier, the snapshot identifier, and
//! the standing each ranking rests on, so a caller who suspects manipulation
//! recomputes and compares. That is the only form of prohibition a remote
//! party can check: requiring an operator to run particular source code, or
//! to price at cost, is not verifiable from outside, while recomputation is
//! verifiable by everyone.
//!
//! Nothing is inserted that the declared policy's evaluation does not yield.
//! There is no paid-placement flag to omit, because there is no code path
//! that could add one.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_algorithms::membership::Membership;
use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg};
use publet_eval::{
    Policy, class_of, evaluate, evidence_for, propagate, trust_edges, unverified_evidence,
};
use publet_graph::load;

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-index",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Resolve a subject under a declared policy (Section 13.3).",
    usage: &["pub-index --policy CID [--class CLASS] [--dir DIR]"],
    examples: &["pub-index --dir corpus --policy pub:sha2-256:..."],
    options: &[
        Opt::value("policy", "CID", "the policy to resolve under (required)"),
        Opt::value("class", "CLASS", "only claims of this class"),
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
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
    let policy_cid = args.value("policy").map(str::to_owned);
    let class_filter = args.value("class").map(str::to_owned);
    // The caller supplies the policy. An index node that chose one for you
    // would be answering a different question from the one you asked.
    let Some(policy_cid) = policy_cid else {
        eprintln!("--policy is required: an index resolves under a declared");
        eprintln!("viewpoint, and there is no default viewpoint to fall back on");
        return Code::Usage.into();
    };
    let Ok(policy_cid) = policy_cid.parse::<Cid>() else {
        eprintln!("--policy must be a CID");
        return Code::Usage.into();
    };

    let graph = match load::from_dir(&dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };

    let Some(policy_object) = graph.object(&policy_cid) else {
        return PROGRAM.fail(
            Code::NoInput,
            format!("the policy {policy_cid} is not in this store"),
        );
    };
    let policy = match Policy::from_object(policy_object) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return Code::No.into();
        }
    };

    // The snapshot the ranking was computed over, so it can be recomputed.
    let members: Vec<String> = graph.cids().iter().map(ToString::to_string).collect();
    let snapshot = Membership::new(members).root();
    let snapshot_cid = Cid::from_digest(HashAlg::Sha2_256, &snapshot)
        .map_or_else(|| "<malformed>".to_owned(), |c| c.to_string());

    let weights = propagate(&policy, &trust_edges(&graph));
    // Section 4.4: what its author did not sign does not count, and is said.
    let left_out = unverified_evidence(&graph, None);
    if !left_out.is_empty() {
        eprintln!(
            "warning: {} annotation(s) or claim(s) not counted, not signed by their author",
            left_out.len()
        );
    }

    let mut rows = Vec::new();
    for cid_text in graph.cids() {
        let Ok(cid) = cid_text.parse::<Cid>() else {
            continue;
        };
        let Some(class) = class_of(&graph, &cid) else {
            continue;
        };
        if let Some(want) = &class_filter
            && class.id() != want
        {
            continue;
        }
        let standing = evaluate(&policy, class, &evidence_for(&graph, &cid), &weights);
        rows.push((cid_text.to_owned(), class.id(), standing));
    }

    // Ordering is by affirm weight then identifier, so two runs over one
    // snapshot produce the same list in the same order.
    rows.sort_by(|a, b| {
        b.2.affirm_weight
            .cmp(&a.2.affirm_weight)
            .then_with(|| a.0.cmp(&b.0))
    });

    for (cid, class, standing) in rows {
        println!(
            r#"{{"cid":"{cid}","class":"{class}","result":"{}","affirm":"{}","policy":"{policy_cid}","snapshot":"{snapshot_cid}"}}"#,
            standing.result.id(),
            standing.affirm_weight,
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
