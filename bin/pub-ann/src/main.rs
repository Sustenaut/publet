//! Assumed accountability and triage (Sections 10.7 and 7.4), plus a few
//! other annotation-kind lookups (usage, subject membership, tags) that
//! share the same shape: read here because the annotation is what carries
//! the claim, never the object it targets.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Args, Code, Opt, Program};
use publet_core::Cid;
use publet_graph::Graph;
use publet_graph::load;

/// Which lookup was requested and the CID it targets.
#[derive(Default)]
struct Targets {
    dir: PathBuf,
    assumptions_by: Option<Cid>,
    triage_of: Option<Cid>,
    usage_of: Option<Cid>,
    subjects_of: Option<Cid>,
    classified_under: Option<Cid>,
    tagged_of: Option<Cid>,
}

impl Targets {
    fn any_set(&self) -> bool {
        self.assumptions_by.is_some()
            || self.triage_of.is_some()
            || self.usage_of.is_some()
            || self.subjects_of.is_some()
            || self.classified_under.is_some()
            || self.tagged_of.is_some()
    }
}

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-ann",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Assumed accountability, triage, usage, subjects and tags: lookups over annotations.",
    usage: &[
        "pub-ann [--dir DIR] --assumptions-by CID",
        "pub-ann [--dir DIR] --triage-of CID",
        "pub-ann [--dir DIR] --usage-of CID",
        "pub-ann [--dir DIR] --subjects-of CID",
        "pub-ann [--dir DIR] --classified-under CID",
        "pub-ann [--dir DIR] --tagged-of CID",
    ],
    examples: &["pub-ann --dir corpus --triage-of pub:sha2-256:..."],
    options: &[
        Opt::value("dir", "DIR", "the corpus directory (default .)"),
        Opt::value(
            "assumptions-by",
            "CID",
            "the assumptions of accountability this key made",
        ),
        Opt::value("triage-of", "CID", "the triage findings on this object"),
        Opt::value("usage-of", "CID", "where this object is used"),
        Opt::value(
            "subjects-of",
            "CID",
            "the subjects this object is placed under",
        ),
        Opt::value(
            "classified-under",
            "CID",
            "the objects placed under this subject",
        ),
        Opt::value("tagged-of", "CID", "the tags on this object"),
    ],
    operands: None,
    commands: &[],
    writes: None,
};

/// A flag's name and how to reach the `Targets` slot it fills.
type FlagSlot = (&'static str, fn(&mut Targets) -> &mut Option<Cid>);

/// Read the parsed options into `Targets`, or `Err` with the exit code to return.
fn targets(args: &Args) -> Result<Targets, ExitCode> {
    let mut targets = Targets {
        dir: PathBuf::from(args.value("dir").unwrap_or(".")),
        ..Targets::default()
    };

    let flags: [FlagSlot; 6] = [
        ("assumptions-by", |t| &mut t.assumptions_by),
        ("subjects-of", |t| &mut t.subjects_of),
        ("classified-under", |t| &mut t.classified_under),
        ("usage-of", |t| &mut t.usage_of),
        ("triage-of", |t| &mut t.triage_of),
        ("tagged-of", |t| &mut t.tagged_of),
    ];

    for (name, slot) in flags {
        let Some(v) = args.value(name) else { continue };
        let Ok(cid) = v.parse::<Cid>() else {
            return Err(PROGRAM.fail(Code::Usage, format!("not a CID: {v}")));
        };
        *slot(&mut targets) = Some(cid);
    }

    if !targets.any_set() {
        return Err(PROGRAM.fail(Code::Usage, "name a lookup; see --help"));
    }
    Ok(targets)
}

/// Print every lookup the caller asked for.
fn print_results(graph: &Graph, targets: &Targets) {
    if let Some(assumer) = &targets.assumptions_by {
        for assumption in graph.assumptions_by(assumer) {
            // Two keys and a basis. There is no field for who holds the
            // assumed key, because writing that down would create the
            // compellable artifact the design exists to avoid.
            println!(
                r#"{{"assumer":"{}","assumed":"{}","grounds":"{}"}}"#,
                assumption.assumer,
                assumption.assumed,
                assumption.basis.id()
            );
        }
    }

    // Subject membership is an annotation rather than a property of the
    // object (R6), so it is read here rather than from the object itself,
    // and competing taxonomies coexist as sets of these by different keys.
    if let Some(target) = &targets.subjects_of {
        for subject in graph.subjects_of(target) {
            println!("{subject}");
        }
    }

    if let Some(subject) = &targets.classified_under {
        for member in graph.classified_under(subject) {
            println!("{member}");
        }
    }

    if let Some(target) = &targets.usage_of {
        for (source, locator) in graph.usage_of(target) {
            println!(
                r#"{{"source":"{}","locator":"{}"}}"#,
                source.replace('"', "\\\""),
                locator.replace('"', "\\\"")
            );
        }
    }

    if let Some(target) = &targets.triage_of {
        for triage in graph.triage_of(target) {
            println!(
                r#"{{"target":"{}","finding":"{}","engine":"{}"}}"#,
                triage.target,
                triage.finding.replace('"', "\\\""),
                triage.engine.replace('"', "\\\"")
            );
        }
    }

    // Section 9.1: the tag is an annotation, never a field on the tagged
    // object itself, so it is read here the same way subject membership is.
    if let Some(target) = &targets.tagged_of {
        for tag in graph.tags_of(target) {
            println!("{tag}");
        }
    }
}

fn main() -> ExitCode {
    let args = match PROGRAM.start() {
        Ok(args) => args,
        Err(code) => return code,
    };
    let targets = match targets(&args) {
        Ok(t) => t,
        Err(code) => return code,
    };

    let graph = match load::from_dir(&targets.dir) {
        Ok(g) => g,
        Err(e) => return PROGRAM.fail(load_code(&e), e),
    };

    print_results(&graph, &targets);
    ExitCode::SUCCESS
}

/// 66 when the corpus could not be read, 65 when what was read is wrong.
fn load_code(e: &load::LoadError) -> Code {
    if matches!(e, load::LoadError::Io(_)) {
        Code::NoInput
    } else {
        Code::Data
    }
}
