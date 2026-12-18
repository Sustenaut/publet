//! Personhood's command-line surface (Section 10.3).
//!
//! Personhood is never required to publish. This binary exists to make two
//! rules observable: that an implementation carrying fewer than two schemes
//! is not conformant, and that within one scope a person holds one key.
//!
//! # The schemes here prove nothing
//!
//! This implementation ships no personhood scheme. A real one wraps a
//! proof system and a published issuer set, and choosing them is a
//! political question the protocol does not answer. What follows are
//! demonstration schemes whose `verify` performs no cryptography at all:
//! they exist so the rules above have something to run against. Their
//! identifiers begin with `demo-` and they refuse to be silent about it,
//! so that a deployment cannot reach for one by accident.

use std::path::PathBuf;
use std::process::ExitCode;

use publet_args::{Code, Opt, Program};
use publet_core::{Cid, HashAlg, Object};
use publet_graph::personhood::{Anonymity, Attestation, Nullifier, Registry, Scheme, SchemeError};

/// A scheme that performs no cryptography. See the module note.
struct Demo {
    id: &'static str,
    anonymity: Anonymity,
}

impl Scheme for Demo {
    fn id(&self) -> &str {
        self.id
    }

    fn anonymity(&self) -> Anonymity {
        self.anonymity
    }

    fn verify(
        &self,
        proof: &[u8],
        _issuer_set: &Cid,
        _scope: &str,
    ) -> Result<Nullifier, SchemeError> {
        // Accepts any non-empty proof. This is not a verification and is
        // not meant to resemble one.
        if proof.is_empty() {
            return Err(SchemeError::BadProof {
                issuer_set: "a demonstration scheme requires a non-empty proof".to_owned(),
            });
        }
        Ok(Nullifier(proof.to_vec()))
    }
}

fn demo(id: &str) -> Option<Demo> {
    match id {
        // Differing anonymity claims, because Section 10.3 requires them to
        // be displayed rather than collapsed into "verified".
        "demo-unlinkable" => Some(Demo {
            id: "demo-unlinkable",
            anonymity: Anonymity {
                unlinkable_across_scopes: true,
                issuer_can_link: false,
                revocation_leaks_linkage: false,
            },
        }),
        "demo-issuer-linkable" => Some(Demo {
            id: "demo-issuer-linkable",
            anonymity: Anonymity {
                unlinkable_across_scopes: true,
                issuer_can_link: true,
                revocation_leaks_linkage: true,
            },
        }),
        _ => None,
    }
}

/// The program's command line: its options, help, `--describe` and exit codes.
const PROGRAM: Program = Program {
    name: "pub-person",
    version: env!("CARGO_PKG_VERSION"),
    summary: "Personhood's command-line surface (Section 10.3), with demonstration schemes only.",
    usage: &[
        "pub-person [--scheme ID]... --schemes",
        "pub-person [--scheme ID]... --attest FILE...",
    ],
    examples: &[
        "pub-person --scheme demo-unlinkable --scheme demo-issuer-linkable --schemes",
        "pub-person --scheme demo-unlinkable --attest attestation.cbor",
    ],
    options: &[
        Opt::value(
            "scheme",
            "ID",
            "carry this scheme: demo-unlinkable or demo-issuer-linkable",
        )
        .many(),
        Opt::flag(
            "schemes",
            "report the schemes carried; exit 1 if fewer than two",
        ),
        Opt::value("attest", "FILE", "verify this personhood attestation").many(),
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
    let mut registry = Registry::new();
    let report = args.flag("schemes");
    let attestations: Vec<PathBuf> = args
        .values("attest")
        .into_iter()
        .map(PathBuf::from)
        .collect();
    for v in args.values("scheme") {
        let Some(scheme) = demo(v) else {
            return PROGRAM.fail(
                Code::Usage,
                format!("unknown personhood scheme `{v}`; carried: demo-unlinkable, demo-issuer-linkable"),
            );
        };
        registry.register(Box::new(scheme));
    }
    if report {
        for id in registry.schemes() {
            let Some(scheme) = demo(id) else { continue };
            let a = scheme.anonymity();
            println!(
                r#"{{"scheme":"{id}","unlinkable_across_scopes":{},"issuer_can_link":{},"revocation_leaks_linkage":{}}}"#,
                a.unlinkable_across_scopes, a.issuer_can_link, a.revocation_leaks_linkage
            );
        }
        if registry.meets_scheme_minimum() {
            return ExitCode::SUCCESS;
        }
        eprintln!(
            "carries {} personhood scheme(s); Section 10.3 requires at least \
             two, so that no single issuer set becomes the registrar of a \
             global knowledge graph",
            registry.schemes().len()
        );
        return Code::No.into();
    }

    if attestations.is_empty() {
        return PROGRAM.fail(Code::Usage, "give --schemes or --attest FILE");
    }

    for path in attestations {
        let bytes = match std::fs::read(&path) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("cannot read {}: {e}", path.display());
                return Code::NoInput.into();
            }
        };
        let cid = Cid::of(&bytes, HashAlg::Sha2_256);
        let parsed = match Object::parse(&bytes).and_then(|p| p.verify(&cid)) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("{e}");
                return Code::No.into();
            }
        };
        let Some(attestation) = Attestation::from_object(parsed.object()) else {
            eprintln!("{}: not a personhood annotation", path.display());
            return Code::No.into();
        };
        match registry.verify(&attestation) {
            Ok(scheme) => println!(
                r#"{{"subject":"{}","scope":"{}","scheme":"{scheme}"}}"#,
                attestation.subject, attestation.scope
            ),
            Err(e) => {
                eprintln!("{e}");
                return Code::No.into();
            }
        }
    }

    ExitCode::SUCCESS
}
