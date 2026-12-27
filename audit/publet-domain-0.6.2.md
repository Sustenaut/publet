---
package: publet-domain
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-26
auditor: pubrules audit prepare (pubrules 0.75.2), judged by Claude
commit: 3304291e0bbe0b49f1cbb91a5e444a8cad689903
last-release: none
---

# Quality audit: publet-domain 0.6.2

Prepared by `pubrules audit prepare` at `d63208e`, against the Rust crate standard named above. publet-domain is a library. 0.6.2 is the version to release (`pubrel next --package publet-domain`), after no earlier release.

The header says "last-release: none", but crates.io has publet-domain 0.6.1, released with the rest of the publet family. 0.6.2 is its first release under its own version.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 18 rules that need judgement were then judged by Claude, reading the whole of the crate's `src/`, `tests/`, README and `TESTING.md`, `SECURITY.md` and `fuzz/fuzz_targets/domain_records.rs`.

What this release adds is `replay`, which follows a history from its genesis and ties it to the domain's manifest, and the documentation, tests and fuzzing that the other published crates have.

When first judged, five things fell short, and all are fixed in Sustenaut/publet#211: an index at the end of `u64` overflowed in `Generation::follows` and `apply` (a debug build panicked, and a release build took generation 0 for the next), four `# Errors` sections claimed more than the code checks, no function stated its cost, the fuzz target did not reach the signature checks, and manifests, closures, witnesses and `records_of` had no test but their examples.

The tree is recorded again after the audits of publet-net, pub-serve, pub-sync and publet-cli. What changed is tests of publet-net, and the steps and one feature of `pub-sync`. The two verdicts that depend on the workspace's tests, §3.1 and §3.3, stand: neither adds a source or an implementation of what this crate computes.

## Blocks a release

None.

## Falls short of the standard

None.

## Worth considering

1. **§3.4 `// covers:` comments** (`crates/publet-domain/tests/domain.rs`). `a_client_far_behind_syncs_in_logarithmic_fetches` and `checkpoints_are_exponentially_spaced` have none. They test `fetches_required` and `checkpoints`, which this crate re-exports from publet-algorithms, so `pubrules doc-coverage` does not count them as items of this crate.
2. **A genesis with a parent** (`crates/publet-domain/src/delta.rs`). `replay` refuses it with `DeltaError::NoGenesis { found: 0 }`, whose message then reads "the history begins at generation 0, not at the genesis, generation 0". The refusal is right, and the words do not say why.

## Judged rules

<!-- rule 1.1 review -->
### §1.1 One sentence on what the crate is for

Verdict: Met. The first paragraph says what a domain is in one sentence and names Section 14. The example after it replays a history of one record against the root its manifest names, which is the crate's central use.

The standard, section 1. Crate documentation, in `lib.rs`: **One sentence on what the crate is for**, then a runnable example of its central use.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 1.2 review -->
### §1.2 Overview

Verdict: Met. The main types and functions are each linked, with what they check. The invariant is stated: `replay` and `apply` compute each root they accept, so the sender need not be trusted. `apply` compares the root after its last record only, which its own documentation says.

The standard, section 1. Crate documentation, in `lib.rs`: **Overview:** the main types and functions, each linked, and the invariants they keep. A table works well for a crate of modules.

What the machine found:
- `crates/publet-domain/src/lib.rs:34`: the Overview section
<!-- /rule -->

<!-- rule 1.3 review -->
### §1.3 A map of the rest of the page

Verdict: Met. The list links Examples, Why this crate?, Related crates, Crate features, Minimum Rust version and Versioning, which are all the sections after the Overview.

The standard, section 1. Crate documentation, in `lib.rs`: **A map of the rest of the page**, with links to its sections.

What the machine found:
- `crates/publet-domain/src/lib.rs:59`: 5 line(s) link to sections of the page before Examples: does the map cover the page?
<!-- /rule -->

<!-- rule 1.4 review -->
### §1.4 Examples

Verdict: Met. The crate page shows a declared removal and how many records a reader far behind fetches. The failures are in the items' own examples, which run too: an unaccounted removal, a hidden one, a skipped index, a left-out addition, another domain's history, a missing genesis, a domain over its bound, a missing dependency, a missing translation, a signature that stops, and a split view.

The standard, section 1. Crate documentation, in `lib.rs`: **Examples:** a cookbook of `## Example: <what it does>` blocks. They show edge cases and failures, not only the happy path: a rejected input, a boundary, a cycle, saturation.

What the machine found:
- `crates/publet-domain/src/lib.rs:70`: the Examples section
<!-- /rule -->

<!-- rule 1.5 review -->
### §1.5 Why this crate?

Verdict: Met. It says concretely what a Merkle root alone leaves out: what changed, why, and which domain it is. Each claim matches the code: `Generation::from_object` refuses a removal with no `ref`, `check_against` one that is not declared, and `replay` a history that never has the manifest's root.

The standard, section 1. Crate documentation, in `lib.rs`: **Why this crate?** What it does that a general-purpose crate would get wrong for this use. Say why, concretely.

What the machine found:
- `crates/publet-domain/src/lib.rs:108`: the Why this crate? section
<!-- /rule -->

<!-- rule 1.6 review -->
### §1.6 Related crates

Verdict: Met. The claims are about what each crate records, so reading is the check, and the text says that the documentation and source were read. In tough 0.24.1, `schema::Snapshot` has a version, an expiry and a map from file to `Metafile`, and nothing about the snapshot before. ct-merkle 0.3.0 proves inclusion and consistency of an append-only log, and has no removal.

The standard, section 1. Crate documentation, in `lib.rs`: **Related crates:** a table of crates doing similar jobs. Give the version checked and why this crate takes another approach. Every claim rests on a check that was actually run: an input tried, a root compared. A crate adopted rather than reimplemented is named too, as something this one builds on.

What the machine found:
- `crates/publet-domain/src/lib.rs:120`: the Related crates section
- `crates/publet-domain/src/lib.rs:127`: `tough` 0.24.1; not a dependency; crates.io: 0.24.1: is the claim checked by a run?
- `crates/publet-domain/src/lib.rs:128`: `ct-merkle` 0.3.0; Cargo.lock: 0.3.0; crates.io: 0.3.0: is the claim checked by a run?
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met. All nine functions that return a `Result` have the section, and each was compared with the code. `Generation::from_object` and `Manifest::from_object` name the fields that are refused, and say how the others read when malformed. `apply`, `replay`, `follows` and the closure checks also say what they do not check.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. Nothing can panic, so there is no section. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and `cargo clippy -p publet-domain --all-targets` passes. The arithmetic was read: the two additions to an index are checked, and `nothing_follows_the_last_index_there_is` tests them at the last `u64`.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met. `replay`, `apply`, `check_depends_closure` and `check_equivalence_closure` state their cost, and it matches their loops: `replay` copies the membership and computes a root for every record. The others make one pass over their input. No result depends on the platform: sets are `BTreeSet`s, and there is no float.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. `Generation::index`, `Manifest::bound`, `Manifest::size` and `Witness::generation` are `u64`. The two `usize`s, in `GenerationError::UndeclaredRemoval`, count entries of sets in memory.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. The crate has no `testdata/` and claims no independent source. What it computes is defined only by the publet specification. The Merkle root under it is publet-algorithms', which has its own vectors.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met. `tests/history.rs` has five properties over random histories: a whole one replays to its last membership, one taken in two parts gives the same, one with a record left out or a stranger added is refused, and a record that hides a removal is malformed.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements the publet domain. The Merkle root and the signatures have their oracles in publet-algorithms and pubsign.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. All 27 claims were read against their tests, and each test calls or asserts on what it names. Two tests of re-exported functions have no comment (see Worth considering).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- `crates/publet-domain/src/signature.rs:417`: // covers: check_records, record_signature, signature_graph
- `crates/publet-domain/src/signature.rs:440`: // covers: check_records, unsigned_accepted
- `crates/publet-domain/src/signature.rs:458`: // covers: check_records, record_signature
- `crates/publet-domain/src/signature.rs:481`: // covers: check_records
- `crates/publet-domain/tests/domain.rs:62`: // covers: Generation::from_object
- 27 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. `domain_records` reads generation records, manifests and witnesses, replays the records, and calls `signature_graph`, `check_records` and `records_of`. It asserts that an accepted history has no gap and ends at the declared root, and that a signature by nobody is refused. The closure checks take a graph the caller already built, whose objects `object_parse` covers.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Met. It has the Documentation link with what the docs cover, Usage with both crates a caller needs, one example that is not on the crate page, the minimum Rust version, and Security. The example runs as a test.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `crates/publet-domain/README.md`: sections publet-domain | Documentation | Usage | Example | Minimum Rust version | Security
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. It gives the private reporting route and a row for publet-domain, says which check runs when, and lists the five bugs fuzzing found. Its fuzzing paragraph names what `domain_records` covers, and the one reader that has no target yet, which is publet-graph's.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `crates/publet-domain/SECURITY.md:35`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:40`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:44`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:47`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:47`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:47`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:74`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-domain/SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met. The sentences are plain, and each states one thing. Nothing planned is written as done: the versioning section says the API check starts from this release.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

## Sections met

- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, MSRV:** the section states 1.88 and the policy.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not.
- **§2, hidden setup:** no example hides a setup line.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 30 items, 19 functions, 0 hidden setup line(s) |
| `cargo doc -p publet-domain --no-deps` | pass |
| `cargo clippy -p publet-domain --all-targets` | pass |
| `cargo test --doc -p publet-domain` | pass (23 doctests) |
| crates.io: the newest release of each Related crates row | 2 asked: 0 newer |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-domain` | pass |
| `cargo +1.88 check --locked -p publet-domain` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "3304291e0bbe0b49f1cbb91a5e444a8cad689903",
 "files": {
  "each:docs": {
   "SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319",
   "crates/publet-domain/README.md": "805ce561f66641844485de2b19d46cd5d111e68b4ea103b81e7fce663dc1ab8b",
   "crates/publet-domain/SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-domain/src/delta.rs": "34022ff8fa98005e9cfcfe4eeaa30072bf02643aeacc149d9967f7eb577bb096",
   "crates/publet-domain/src/generation.rs": "2754b25920441fdcfce42981dbd5b6ff1c816e47ce9d57510e738f02eeed01d1",
   "crates/publet-domain/src/lib.rs": "4cb9962aff9ff4875b1f07cb2723a8691751d642065387d342cfb933a8dc20f8",
   "crates/publet-domain/src/manifest.rs": "1e250e056363b449473ed813c64c6009f6d8751a056463d55601608d5f947980",
   "crates/publet-domain/src/signature.rs": "46e8e98c523d3e6a5d2be8557b0d6804779c6220104450ebf8ecadfff66ccfee",
   "crates/publet-domain/src/witness.rs": "aa10d93b5c451a84c3a8dad1005986d1aa2af012e4df6c19c9fad27aad6265ae"
  }
 },
 "package": "publet-domain",
 "rules": {
  "1.1": {
   "parts": {
    "crate-docs": "0b62738ceeb9f56403e02c62188f85bb55019560abf4343be22ddb879f77aa1c"
   },
   "status": "judged",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "parts": {
    "crate-docs": "0b62738ceeb9f56403e02c62188f85bb55019560abf4343be22ddb879f77aa1c"
   },
   "status": "judged",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "parts": {
    "crate-docs": "0b62738ceeb9f56403e02c62188f85bb55019560abf4343be22ddb879f77aa1c"
   },
   "status": "judged",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "parts": {
    "crate-docs": "0b62738ceeb9f56403e02c62188f85bb55019560abf4343be22ddb879f77aa1c"
   },
   "status": "judged",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "parts": {
    "crate-docs": "0b62738ceeb9f56403e02c62188f85bb55019560abf4343be22ddb879f77aa1c"
   },
   "status": "judged",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "parts": {
    "crate-docs:related": "03bf3fa2ae824c2dd78332ac8c3e61b7fa503f856e36f94cc370b4b66e4966a4",
    "lock:related": "4f1e2c634f1ad36ab78c6cf77e9a8e4c23e3301c4873c5496cafc94b4716fbf0"
   },
   "status": "judged",
   "text": "6e21809d892ae930004162bffd5b41a070da1aaff53453a00410f79b8b56cbae"
  },
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "2.3": {
   "parts": {},
   "status": "judged",
   "text": "1a07a9ec26aae72ed602238178709eb4bedcb9b6ad9d263acf7f10f530500db5"
  },
  "2.4": {
   "parts": {},
   "status": "judged",
   "text": "9e7adb30b1a612fdf337c1934188e2e5f5bab58622a16fb7b4311cf47c0bc141"
  },
  "2.5": {
   "parts": {},
   "status": "judged",
   "text": "dc28286fe91d518c8b3f8910b562ed881ff8e964573a7644a300381819656b32"
  },
  "2.7": {
   "parts": {},
   "status": "judged",
   "text": "a2faeaf353c0bbf24571ed11a0e5552525814f0a6b521965121651b790c28cd5"
  },
  "3.1": {
   "parts": {
    "testdata": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "tests": "8b9c7d0b5fef82fad45d08a75a132fc8fa9f6449191d56810285a10401b2b16c"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "1907fd79150996326947dfa4ce6ed71ea4621bd4319e972a767d8704b42d488e"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "1907fd79150996326947dfa4ce6ed71ea4621bd4319e972a767d8704b42d488e",
    "tests": "8b9c7d0b5fef82fad45d08a75a132fc8fa9f6449191d56810285a10401b2b16c"
   },
   "status": "judged",
   "text": "0d68534cd0642375f3ec136c4474fc1c8af2b375092a2dd13d200467a9568be2"
  },
  "3.4": {
   "parts": {},
   "status": "judged",
   "text": "71376b49ec2616e319b7a929ceaf1c94549cc55ab180bbf275f33732a9303b4a"
  },
  "4.1": {
   "parts": {
    "fuzz": "325a2d6daca5c6fd312200cbc987542a7b0a45c1b1ced9d792d19d0c5c409d34"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "parts": {
    "crate-docs": "0b62738ceeb9f56403e02c62188f85bb55019560abf4343be22ddb879f77aa1c",
    "readme": "805ce561f66641844485de2b19d46cd5d111e68b4ea103b81e7fce663dc1ab8b"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "79c67e81ddd83c6c4ab834c7a2196adac4ed0b9b323ac503b921a882633d03cf",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c075d476f6099ac5db45f467aef73c3c8adf2e6a67b755b57ec72ef1fb0cbb05",
    "workflows": "8457369b18ddb645313fcae4864a8e47cc7a0babe5c8e0b1285a649c4fd5158b"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
