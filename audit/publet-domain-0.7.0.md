---
package: publet-domain
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a6817e70c1258467919293839e8f3dbbf21c3ae6
last-release: publet-domain-v0.6.2
---

# Quality audit: publet-domain 0.7.0

Prepared by `pubrules audit prepare` at `ad53d48` plus uncommitted changes, against the Rust crate standard named above. publet-domain is a library. 0.7.0 is the version to release (`pubrel next --package publet-domain`), after `publet-domain-v0.6.2`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 11 rules that need judgement for this release were then judged by Claude for what changed since 0.6.2 (`git diff publet-domain-v0.6.2..HEAD -- crates/publet-domain`), reading the change, the functions and tests of `src/signature.rs` around it, and `fuzz/fuzz_targets/domain_records.rs`. 7 more verdicts are carried.

What this release changes is that `signature_graph` keeps key-link objects (`publet_graph::KEY_LINK`, Section 10.5 of the specification), which Sustenaut/publet#234 added. So `check_records` and `check_publisher`, through `Graph::continues_key`, follow a key made without `rotates` back to the key that a link both keys signed names. The other unreleased changes are to the supply-chain record.

## Blocks a release

None. The two findings of the prepare, §5.4 and RS-PKG-01, are that publet-graph 0.7.0 is not on crates.io yet: see Sections met.

## Falls short of the standard

None.

## Worth considering

1. **§3.4 `// covers:` comments** (`crates/publet-domain/tests/domain.rs`). carried from 0.6.2: `a_client_far_behind_syncs_in_logarithmic_fetches` and `checkpoints_are_exponentially_spaced` have none. They test `fetches_required` and `checkpoints`, which this crate re-exports from publet-algorithms, so `pubrules doc-coverage` does not count them as items of this crate.
2. **A genesis with a parent** (`crates/publet-domain/src/delta.rs`). carried from 0.6.2: `replay` refuses it with `DeltaError::NoGenesis { found: 0 }`, whose message then reads "the history begins at generation 0, not at the genesis, generation 0". The refusal is right, and the words do not say why.
3. **No test of this crate gives `signature_graph` a key link** (`crates/publet-domain/src/signature.rs`). What this release changes is tested in publet-net's `tests/linked.rs`, where `sync` calls `signature_graph` and then `check_records`: a domain whose later records a linked key signed is taken in, and one whose link only one key signed is refused. A test here of `check_records` over a linked key would show it where the change is.

## Judged rules

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met. `signature_graph`, the one function this release changes, returns a `Graph` and no `Result`. The sections of `check_records` and `check_publisher` still hold: a record signed by a key a link continues is now accepted, and that is what "does not continue" in them means by Section 10.5. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. All nine functions that return a `Result` have the section, and each was compared with the code. `Generation::from_object` and `Manifest::from_object` name the fields that are refused, and say how the others read when malformed. `apply`, `replay`, `follows` and the closure checks also say what they do not check. The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...". The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. The change compares the kind of an object with `KEY_LINK`, and can panic nowhere. `cargo clippy -p publet-domain --all-targets` passes under the workspace's denials. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Nothing can panic, so there is no section. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and `cargo clippy -p publet-domain --all-targets` passes. The arithmetic was read: the two additions to an index are checked, and `nothing_follows_the_last_index_there_is` tests them at the last `u64`. The standard, section 2. Item documentation: **`# Panics`** wherever something can panic. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met. `signature_graph` still makes one pass over `objects`, with one more comparison for each. No result depends on the platform. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `replay`, `apply`, `check_depends_closure` and `check_equivalence_closure` state their cost, and it matches their loops: `replay` copies the membership and computes a root for every record. The others make one pass over their input, `check_publisher` over the records it is given. No result depends on the platform: sets are `BTreeSet`s, and there is no float. The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ. The machine found nothing to check here: read the code...
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. The change adds no size, index or length. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `Generation::index`, `Manifest::bound`, `Manifest::size` and `Witness::generation` are `u64`. The two `usize`s, in `GenerationError::UndeclaredRemoval`, count entries of sets in memory. The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory. The machine found nothing to check here: read the code and doc...
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable, as for 0.6.2. The crate has no `testdata/` and claims no independent source. What it computes is defined only by the publet specification.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met. 0.6.2's verdict stands: `tests/history.rs` has the same five properties, and the change does not touch what they cover. Key links are tested by example (Worth considering 3).

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `tests/history.rs` has five properties over random histories: a whole one replays to its last membership, one taken in two parts gives the same, one with a record left out or a stranger added is refused, and a record that hides a removal is malformed. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. What the machine found: - proptest is a dev-dependency
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable, as for 0.6.2. No established crate implements the publet domain.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. The five claims in `src/signature.rs` moved three lines with the change, and were read again: each test builds its graph with `signature_graph` and calls what it names. Nothing in this crate gives `signature_graph` a key link (Worth considering 3). The rest is 0.6.2's verdict.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. All 27 claims were read against their tests, and each test calls or asserts on what it names. Two tests of re-exported functions have no comment (see Worth considering). The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area. To judge: is the claim true? What the machine found: - `crates/publet-domain/src/signature.rs:566`: // covers: check_records, record_signature, signature_graph - `crates/publet-domain/src/signature.rs:589`: // covers: c...
- `crates/publet-domain/src/signature.rs:569`: // covers: check_records, record_signature, signature_graph
- `crates/publet-domain/src/signature.rs:592`: // covers: check_records, unsigned_accepted
- `crates/publet-domain/src/signature.rs:610`: // covers: check_records, record_signature
- `crates/publet-domain/src/signature.rs:633`: // covers: check_records
- `crates/publet-domain/src/signature.rs:687`: // covers: check_publisher
- 29 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. `domain_records` calls `signature_graph` on whatever objects the fuzzer makes, a key link among them, and then `check_records` and `check_publisher`. The rest is 0.6.2's verdict.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `domain_records` reads generation records, manifests and witnesses, replays the records, and calls `signature_graph`, `check_records`, `check_publisher` and `records_of`. It asserts that an accepted history has no gap and ends at the declared root, that a signature by nobody is refused, and that a record nobody vouches for is. The closure checks take a graph the caller already built, whose objects `object_parse` covers. The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz targe...
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. `SECURITY.md` changed for this release only in its supported-versions table, where publet-domain now says "the latest 0.7.x" (it said 0.6.x, which a 0.7.0 package would have got wrong), publet-store gained a row, and the list of `SUPPLY-CHAIN.md` files names publet-store. The rest is as at 0.6.2, and still true: the workflow changes since then move pinned versions only. It gives the private reporting route and a row for publet-domain, says which check runs when, and lists the five bugs fuzzing found.

Judged again after `c941d76` (Sustenaut/publet#237), which changed `.github/workflows/change-notes.yml` after the commit this report first audited: its `propose` job now installs the cargo-public-api that the pinned pubdep reads with, and may run for 30 minutes instead of 20. That job only reports the changes a pull request could record; it is `continue-on-error` and runs none of the checks `SECURITY.md` names (cargo deny, cargo vet, OSV-Scanner, fuzzing), which still run from `ci.yml` as stated. The nightly's move of `integrations.yml` to v0.30.1 is a pin. The verdict stands.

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

Verdict: Met. The one sentence this release changes, in `signature_graph`'s docs, says what the graph keeps and links `KEY_LINK`. The rest is 0.6.2's verdict.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-domain/src/signature.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. The sentences are plain, and each states one thing. Nothing planned is written as done: the versioning section says the API check starts from this release. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

## Carried from 0.6.2

<!-- rule 1.1 carried -->
### §1.1 One sentence on what the crate is for (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.2 carried -->
### §1.2 Overview (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.3 carried -->
### §1.3 A map of the rest of the page (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.4 carried -->
### §1.4 Examples (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.5 carried -->
### §1.5 Why this crate? (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.6 carried -->
### §1.6 Related crates (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs:related`, `lock:related`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 5.5 carried -->
### §5.5 The README is short and different from the crate docs (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`readme`, `crate-docs`) changed since 0.6.2, whose report (`audit/publet-domain-0.6.2.md`) gives the reasons.

Read again for 0.7.0: the README's Usage line said `publet-domain = "0.6"`, which below 1.0 Cargo reads as `<0.7.0`, so a reader of 0.7.0's README would have got 0.6.2. This audit changed it to `"0.7"` (`crates/publet-domain/README.md:21`); nothing else in the README changed.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-graph 0.7.0 is on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-domain` failing, because crates.io's publet-graph 0.6.2 has no `KEY_LINK`, which `signature_graph` uses. Packaged together, as in the joint dry run under Checks run, all eight build, each against the packages of the others and not against the workspace. The release cuts publet-graph 0.7.0 with this crate. Publish it first.
- **§5.4 docs.rs build: met once publet-graph 0.7.0 is on crates.io.** The packaged crate's docs fail against crates.io's publet-graph 0.6.2 on one warning, "unresolved link to `publet_graph::KEY_LINK`" (`src/signature.rs:413`), for the same reason. Built with publet-graph's package from the joint dry run, they give no warning.
- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, MSRV:** the section states 1.88 and the policy.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not.
- **§2, hidden setup:** no example hides a setup line.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 31 items, 20 functions, 0 hidden setup line(s) |
| `cargo doc -p publet-domain --no-deps` | pass |
| `cargo clippy -p publet-domain --all-targets` | pass |
| `cargo test --doc -p publet-domain` | pass (24 doctests) |
| crates.io: the newest release of each Related crates row | 2 asked: 0 newer |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | fails |
| `cargo publish --dry-run --locked -p publet-domain` (with --allow-dirty: the tree has uncommitted changes) | fails |
| `cargo +1.88 check --locked -p publet-domain` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo publish --dry-run --locked --allow-dirty -p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli` (before the versions are raised) | pass |
| `cargo +nightly doc --no-deps --all-features` in the packaged crate, with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` and publet-graph patched to the package that dry run made | pass, no warnings |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "a6817e70c1258467919293839e8f3dbbf21c3ae6",
 "files": {
  "each:docs": {
   "SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9",
   "crates/publet-domain/README.md": "7e2042e126afdd13f3041a04334667cd04c2c3d2c8bf30ff189a9e2099c44914",
   "crates/publet-domain/SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-domain/src/delta.rs": "34022ff8fa98005e9cfcfe4eeaa30072bf02643aeacc149d9967f7eb577bb096",
   "crates/publet-domain/src/generation.rs": "2754b25920441fdcfce42981dbd5b6ff1c816e47ce9d57510e738f02eeed01d1",
   "crates/publet-domain/src/lib.rs": "0b157fd625a3df9c8f47c677434e3c2690e3ca3c1418bf30ddd959d3f7c757cd",
   "crates/publet-domain/src/manifest.rs": "1e250e056363b449473ed813c64c6009f6d8751a056463d55601608d5f947980",
   "crates/publet-domain/src/signature.rs": "1ec5aae1eaabc2d950a02dcf916b1983e8383f985a19e999297843424f9a26de",
   "crates/publet-domain/src/witness.rs": "aa10d93b5c451a84c3a8dad1005986d1aa2af012e4df6c19c9fad27aad6265ae"
  }
 },
 "package": "publet-domain",
 "rules": {
  "1.1": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "c863b27c1a26a7458f58d1cb5269ccaeb80a0e311f99258a80e4e514e93eec45"
   },
   "status": "carried",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "c863b27c1a26a7458f58d1cb5269ccaeb80a0e311f99258a80e4e514e93eec45"
   },
   "status": "carried",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "c863b27c1a26a7458f58d1cb5269ccaeb80a0e311f99258a80e4e514e93eec45"
   },
   "status": "carried",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "c863b27c1a26a7458f58d1cb5269ccaeb80a0e311f99258a80e4e514e93eec45"
   },
   "status": "carried",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "c863b27c1a26a7458f58d1cb5269ccaeb80a0e311f99258a80e4e514e93eec45"
   },
   "status": "carried",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs:related": "03bf3fa2ae824c2dd78332ac8c3e61b7fa503f856e36f94cc370b4b66e4966a4",
    "lock:related": "4f1e2c634f1ad36ab78c6cf77e9a8e4c23e3301c4873c5496cafc94b4716fbf0"
   },
   "status": "carried",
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
    "tests": "3028d88e25c90c35fcaeff1969eeadfc1fcc94f54335cc5e15eba7d09460ce62"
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
    "tests": "3028d88e25c90c35fcaeff1969eeadfc1fcc94f54335cc5e15eba7d09460ce62"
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
    "fuzz": "1ce5051294ef9e0cc3850e9708b3943a0005680bf2ff103f130783bf5dbf6cd9"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "c863b27c1a26a7458f58d1cb5269ccaeb80a0e311f99258a80e4e514e93eec45",
    "readme": "7e2042e126afdd13f3041a04334667cd04c2c3d2c8bf30ff189a9e2099c44914"
   },
   "status": "carried",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "79c67e81ddd83c6c4ab834c7a2196adac4ed0b9b323ac503b921a882633d03cf",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "a0d7d1c27c59440100281ae094f03f5082c7bd63f157946033c0f8a8b6b51731",
    "workflows": "0ce5f05591d5f3dc69fd230eb7e5d45658b3b729d43e34372dc48d28dbb8be9a"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
