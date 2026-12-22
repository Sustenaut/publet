---
package: publet-lint
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-19
auditor: rust-crate-quality
commit: 269b8c476af3b4b87524575b6688d98592ca5c5e
last-release: none
---

# Quality audit: publet-lint 0.6.2

Prepared by `pubrules audit prepare` at `0340bf4`, against the Rust crate standard named above. publet-lint is a library. 0.6.2 is the version to release (`pubrel next --package publet-lint`). The header says "last-release: none", but crates.io has publet-lint 0.6.1 (`cargo info publet-lint@0.6.1`), released with the rest of the publet family before each crate had its own tag. No `publet-lint` tag exists, so no diff against 0.6.1 was read.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 12 rules that need judgement were then judged against the code at `0340bf4`. That meant reading the crate's `src/lib.rs`, `tests/atomicity.rs`, `TESTING.md` and `Cargo.toml`, the repository's `SECURITY.md`, `Makefile` and `release.json`, the specification's Section 5.7, and the one caller of the crate (`publet_graph::lint`). It also meant running the checks listed at the end against publet-lint itself.

This release changes only the manifest: `rust-version` is now 1.88, down from the workspace's 1.98 that 0.6.1 stated. Lowering the minimum Rust version in a patch release is allowed: the standard forbids only raising it. The crate builds on 1.88 (`cargo +1.88 check --locked -p publet-lint`), and `make msrv` compiles it on 1.88 as a dependency of publet-graph.

Finding 1 blocked the release when judged: publet-lint was released on its own but not in the Makefile's `PUBLISHED`, so it had no `SUPPLY-CHAIN.md`. It is fixed in `37f650c` (see Sections met). Eighteen findings fall short of the standard and two are worth considering. This file should be committed with the release's changes.

## Blocks a release

Finding 1 blocked when judged and is fixed before release: see Sections met.

## Falls short of the standard

2. **§1.1 one sentence and an example** (`crates/publet-lint/src/lib.rs`). the crate docs have no runnable example before their first heading.
3. **§1.2 Overview** (`crates/publet-lint/src/lib.rs`). the crate docs have no Overview section.
4. **§1.4 Examples** (`crates/publet-lint/src/lib.rs`). the crate docs have no Examples section.
5. **§1.5 Why this crate?** (`crates/publet-lint/src/lib.rs`). the crate docs have no Why this crate? section.
6. **§1.6 Related crates** (`crates/publet-lint/src/lib.rs`). the crate docs have no Related crates section.
7. **§1.7 Crate features** (`crates/publet-lint/src/lib.rs`). the crate docs have no Crate features section.
8. **§1.8 Minimum Rust version** (`crates/publet-lint/src/lib.rs`). the crate docs have no Minimum Rust version section.
9. **§1.9 Versioning** (`crates/publet-lint/src/lib.rs`). the crate docs have no Versioning section.
10. **§1.3 a map of the page** (`crates/publet-lint/src/lib.rs`). no line before Examples links to the page's sections.
11. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `documentation` is not set.
12. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `keywords` is not set.
13. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `categories` is not set.
14. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). there is no explicit `include` list.
15. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `[package.metadata.docs.rs]` does not set `all-features = true`.
16. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `[package.metadata.docs.rs]` rustdoc-args lack `--generate-link-to-definition`.
17. **§5.5 The crate has no README** (`crates/publet-lint/`). The package ships none (`cargo package --list -p publet-lint`: `Cargo.toml`, `TESTING.md`, `src/lib.rs`, `tests/atomicity.rs` and Cargo's own files), so crates.io shows no README for publet-lint. The machine read the repository's `README.md`, which describes the whole of publet and is not this crate's README. The standard asks for a short README with a Documentation link, Usage, one example, Minimum Rust version and Security. RS-DOC-02 asks that its examples run as doctests. publet-graph's `crates/publet-graph/README.md` and its `ReadmeDoctests` item are the pattern. This replaces the machine's two findings on `README.md` (no Usage, no Minimum Rust version).
19. **RS-DOC-01: there is no `_documentation` module** (`crates/publet-lint/src/lib.rs`). The crate renders no `testing`, `supply_chain`, `security` or `changelog` page on docs.rs, although it ships `TESTING.md`. `make doc` and `pubrules sync --check` pass because neither treats publet-lint as a published library. The `supply_chain` page needs finding 1's file first.
20. **§3.4 No test says what it covers** (`crates/publet-lint/tests/atomicity.rs`). None of the 13 tests has a `// covers:` comment, so `TESTING.md` says "0 items name the tests that cover them". Twelve of the 13 exercise `check`, directly or through the helpers `tests_that_fired`, `fired_non_atomic` and `fired` (`atomicity.rs:12-29`), and each can say `// covers: check`. The thirteenth, `nothing_here_compares_two_publets` (`:212`), reads `src/lib.rs` as text and calls nothing.

## Worth considering

22. **§3.2 property tests** (`crates/publet-lint/Cargo.toml`). proptest is not a dev-dependency. The crate states few invariants, and its tests pin the cases that matter (a decimal is not a second sentence, an identifier is not a pile of quantities). Two invariants would suit a property test: `check` returns for any string, including one whose lowercase form has a different length; and with `atomic` false its findings are a subset of those with `atomic` true.
23. **§10.1 Writing** (`crates/publet-lint/src/lib.rs:110`, `:281`). Two doc lines join two ideas with a semicolon: the example comment "The same content as a method is not two assertions; it is two steps.", and the private `is_identifier` docs. The rest of the crate's docs are plain and specific.

## Judged rules

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met, as not applicable. The crate's one public function, `check`, returns `Vec<Finding>` and cannot fail, so it has no `# Errors` section to write. A claim it flags is a `Finding`, not an error, which the crate root says (`lib.rs:3-6`).

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. No public function can panic, so no `# Panics` section is needed. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` and warns on `missing_panics_doc`, and `cargo clippy -p publet-lint --all-targets --all-features -- -D warnings` passes. The two string slices in `mentions` (`lib.rs:223-224`) take their bounds from `match_indices` on the same string, so both fall on character boundaries. Every other index goes through `get` or `checked_sub` (`lib.rs:62`, `:242-245`, `:289-290`).

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met. `check` makes a few linear passes over one claim's text, and one more for each term the caller names. It is not a traversal or a proof, so a `# Complexity` section is not needed. Nothing depends on the platform: the checks are byte and `char` comparisons and `str::to_lowercase`, whose Unicode tables come with the Rust version, not the target.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. The crate's public types carry no size, index or length: `Finding` holds a `&'static str` and a `String`, and `Term` a `&str` and a `bool`. The only `usize`s are private: `CONTENT_CEILING` and the counts `check` makes of the string in this machine's memory.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. publet-lint has no `testdata/` and no `tests/vectors.rs`, and claims no independent source. Its tests are heuristics that Section 5.7 of the publet specification asks for and does not define case by case (`design/spec/specification.md:693`), so no RFC, other implementation or published suite exists to draw cases from.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering: finding 22. There are no property tests. The crate's behaviour is a handful of text heuristics, and the example-based tests pin each edge case the code comments name. Two invariants would still suit a property test.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements Section 5.7's authoring tests, so there is no oracle to compare with. The crate has no dev-dependencies.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short: finding 20. No test has a `// covers:` comment, so there is no claim to check. Read for this judgement: 12 of the 13 tests call `check`, and one reads the source.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. `check` takes text that can come from a corpus: `pub-lint` (`bin/pub-lint/src/main.rs:75`) runs it on every claim through `publet_graph::check_in`. But it does not parse or verify that text. It scans it for words and digits and returns findings, and builds no structure another function relies on. It has no panicking path (see §2.4). No other public function takes outside input.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short: finding 17. publet-lint has no README, and its package ships none. The sections listed below are the repository's README, which describes all of publet.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Guards | Status | Licence
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met (was falls short; finding 21 fixed in `8311ee0`). `SECURITY.md`'s supported-versions table now has a row for publet-lint (the latest 0.6.x, tags `publet-lint-vX.Y.Z`), as David decided on 2026-12-19, and its supply-chain paragraph links publet-lint's `SUPPLY-CHAIN.md`, which ships in the package. Before: Falls short: finding 21, and finding 1 for the `SUPPLY-CHAIN.md` that `SECURITY.md:47` promises. It says how to report privately (`SECURITY.md:3-12`). It says what CI checks, when, and in each release, and the machine matched each check to `ci.yml`. It lists the five bugs fuzzing found. But it has no supported-versions row for publet-lint, and the crate does not ship it.

Judged again after `1f8a505` (nightly #180 and the pubrules 0.66.2/0.67.0 moves): unchanged. Since `3a6df5e` publet's own workflow files changed only in pins: `ci.yml` calls pubrules' `rust-ci.yml` at v0.67.0 (was v0.65.1) and passes the plan's new `release` block (`records`/`versions` globs); the release workflow moved to pubrel v0.10.2 and the integrations scan to v0.27.11. The workflows `rust-ci.yml` calls moved with it: `job-tested.yml` (pubrules#399, `fa890fb`) now treats a release pull request's commit, one that changes only release records, non-code files and manifest version lines, as already tested, so the jobs publet's plan marks `untested` (gates with cargo deny and cargo vet, OSV-Scanner, and fuzz on push) take the merge base's run for that commit instead of running again. The verdict stands: such a commit has the same code and the same dependency set as its merge base, whose run did check them; every other pull request and push to `main` runs these checks as before, the merge queue still runs fuzz, and the nightly schedule runs all of them. `pubrules audit prepare` at `1f8a505` still matches each check `SECURITY.md` names to `ci.yml` on the same events.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `SECURITY.md:31`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:36`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:40`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:43`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:43`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:43`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:65`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:66`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:70`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:72`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:75`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met, apart from finding 23. The README lines listed below belong to the repository README, which is outside this crate. The crate's own docs say what each test does and why, name Section 5.7, Section 4.5 and Appendix B.6, and use no "simply", "just" or marketing words. Two claims were checked against the specification: Section 5.7 forbids deduplication by content similarity (`specification.md:740`), and the 4096-byte content ceiling is Section 4.5's (`:512`).

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- `README.md:28`: two ideas joined by a semicolon
- `README.md:31`: two ideas joined by a semicolon
- `README.md:33`: two ideas joined by a semicolon
- `README.md:36`: two ideas joined by a semicolon
- `README.md:284`: two ideas joined by a semicolon
- `README.md:293`: two ideas joined by a semicolon
- `README.md:315`: two ideas joined by a semicolon
- `README.md:320`: two ideas joined by a semicolon
- `README.md:331`: two ideas joined by a semicolon
- `README.md:332`: two ideas joined by a semicolon
- `README.md:337`: two ideas joined by a semicolon
- `README.md:362`: two ideas joined by a semicolon
- `README.md:379`: two ideas joined by a semicolon
- `README.md:386`: two ideas joined by a semicolon
- `README.md:423`: two ideas joined by a semicolon
- `README.md:429`: two ideas joined by a semicolon
- `README.md:441`: two ideas joined by a semicolon
- `README.md:452`: two ideas joined by a semicolon
- `README.md:566`: two ideas joined by a semicolon
- `README.md:575`: two ideas joined by a semicolon
- and 5 more
<!-- /rule -->

## Sections met

- **Fixed before release (was finding 21), in `8311ee0`.** `SECURITY.md`'s supported-versions table now has a row for publet-lint (the latest 0.6.x, tags `publet-lint-vX.Y.Z`), as David decided on 2026-12-19, and its supply-chain paragraph links publet-lint's `SUPPLY-CHAIN.md`, which ships in the package.
  What the finding said:
  21. **§7.1 `SECURITY.md` does not cover publet-lint** (`SECURITY.md:18-22`). It says how to report privately, what is checked and when, and what fuzzing found. But its "Supported versions" table lists `publet-cli`, `publet-core` and `publet-algorithms` only, and publet-lint is released on its own. The package also ships no `SECURITY.md` (publet-core and publet-graph ship it through a symlink). A supported-versions row for publet-lint is a policy, for a person to confirm.
- **Fixed before release (were findings 1, blocking, and 18).** In `37f650c`, the Makefile's `PUBLISHED` names publet-lint (`Makefile:72`), so `make supply-chain` wrote `crates/publet-lint/SUPPLY-CHAIN.md` ("0 dependencies") and `make supply-chain-check`, `doc-coverage-check`, `publish-check` and `msrv` cover it; `guard-msrv` checks every crate in `PUBLISHED`. `crates/publet-lint/LICENSE` and `SECURITY.md` link to the repository's, so `cargo package --list -p publet-lint` now ships both. `make -k check msrv` passes at `37f650c`.
  What the findings said:
  1. **RS-SUP-02: there is no `SUPPLY-CHAIN.md`** (`crates/publet-lint/`). `.venv/bin/pubrules supply-chain --check publet-lint` exits 1 ("stale; run `make supply-chain`"). `make supply-chain-check` passes only because `SUPPLY_CHAIN_CRATES` is `$(PUBLISHED)` (`Makefile:74`), which is publet-core, publet-algorithms and publet-graph. `SECURITY.md:47` promises that every published crate ships one, so 0.6.2 would make that sentence false. **Fix:** add `publet-lint` to `PUBLISHED` in `Makefile:72`, run `make supply-chain`, and commit `crates/publet-lint/SUPPLY-CHAIN.md`. It ships with no other change, because the crate has no `include` list and Cargo's default takes every file in the crate directory. In a scratch copy of `0340bf4`, `pubrules supply-chain publet-lint` wrote the file ("0 dependencies") and the check then passed. Adding the crate to `PUBLISHED` also puts it under `doc-coverage-check` (its `TESTING.md` is current), `publish-check` (`cargo publish --dry-run --locked -p publet-lint` passes) and `msrv` (it builds on 1.88). `guard-msrv` then names publet-lint twice, which is harmless; its extra ` publet-lint` (`Makefile:81`) can go.
  18. **RS-PKG-01: the package ships no licence file** (`crates/publet-lint/Cargo.toml`). `license` is Apache-2.0, but `cargo package --list -p publet-lint` shows no `LICENSE`. publet-core and publet-graph ship one through a symlink to `../../LICENSE` named in their `include`. `make publish-check` does not package publet-lint, for the reason in finding 1. This is a packaging change for a person: add the symlink, and name `"/LICENSE"` in the `include` list of finding 14.
- **§2, examples:** every example uses `?`, with the error plumbing hidden. `check`'s one example calls nothing that returns a `Result`.
- **§2, error types:** the crate has no error type.
- **§2, hidden setup:** no example hides a setup line.
- **§2.3 `# Errors`, §2.4 `# Panics`, §2.5 domain sections, §2.7 word size, §3.1 test vectors, §3.3 oracles, §4.1 fuzzing:** met (see Judged rules).
- **RS-DOC-04, an example for every public function:** 1 of 1, by `pubrules doc-coverage --check publet-lint`; its `TESTING.md` is current.
- **§1.8 and §6, MSRV:** `rust-version` falls from 1.98 to 1.88 in a patch release, which the policy allows. It builds on 1.88.
- **§5, include:** met only because there is nothing to check: there is no `include` list (finding 14).
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`. It packages publet-lint since `37f650c`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings. This was run again for this judgement.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 3 items, 1 functions, 0 hidden setup line(s) |
| `cargo doc -p publet-lint --no-deps` | pass |
| `cargo clippy -p publet-lint --all-targets` | pass |
| `cargo test --doc -p publet-lint` | pass (1 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-lint` | pass |
| `cargo +1.88 check --locked -p publet-lint` (MSRV) | pass |
| `make doc-coverage-check` (publet-core, publet-algorithms and publet-graph, `Makefile:72`) | pass; does not check publet-lint |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (publet-core, publet-algorithms and publet-graph) | pass; does not check publet-lint |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement:** `cargo test -p publet-lint --all-features` | pass: 13 tests, 1 doctest |
| `cargo clippy -p publet-lint --all-targets --all-features -- -D warnings` | pass |
| `cargo +1.88 check --locked -p publet-lint` | pass |
| docs.rs build again, from `cargo package --no-verify -p publet-lint` unpacked outside the repository | pass, no warnings |
| `cargo package --list -p publet-lint` | 7 files; no `LICENSE`, `README.md`, `SECURITY.md` or `SUPPLY-CHAIN.md` (findings 1, 17, 18, 21) |
| `.venv/bin/pubrules doc-coverage --check publet-lint` | pass |
| `.venv/bin/pubrules supply-chain --check publet-lint` | **fail**: no `SUPPLY-CHAIN.md` (finding 1); passes after generating in a scratch copy |
| `make lint`, `make doc`, `make guard-msrv` | pass |
| `cargo info publet-lint@0.6.1` | 0.6.1 on crates.io, `rust-version` 1.98 |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **A diff against 0.6.1:** no `publet-lint` tag exists.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "269b8c476af3b4b87524575b6688d98592ca5c5e",
 "files": {
  "each:docs": {
   "README.md": "6d081c4df846f3f79f6c1ff6e75ab4e2e1bf1b1028fd3b86c9c3a1b0f7bcd06b",
   "SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5",
   "crates/publet-lint/SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-lint/src/lib.rs": "f098c250fb42d271bdd8b5f1aaedc991c4d278b0d52d1c2f9726db5eb102060b"
  }
 },
 "package": "publet-lint",
 "rules": {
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
    "tests": "f21a485815cd5ac3657adff0e8e1eac69e9edfbdd4ddae718f113a48c57c04e1"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb",
    "tests": "f21a485815cd5ac3657adff0e8e1eac69e9edfbdd4ddae718f113a48c57c04e1"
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
    "fuzz": "5613ef7dfb7a72b8105b4b050a888d3aee2d1362a0716c63a6fa97f2a075ca81"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "parts": {
    "crate-docs": "63545b278bb21074e6757f4078b58fbb892f2025791d6ce0c355ebec735b5889",
    "readme": "6d081c4df846f3f79f6c1ff6e75ab4e2e1bf1b1028fd3b86c9c3a1b0f7bcd06b"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "07af7c2d013f21f16bf2d7158a06d4b906416b02ed1244f4150a29fa8e50554c",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c1879c066f2f543d2089591506dec8925cd5af12cc7c565c4918b27028567e0f",
    "workflows": "ac6c410e0e5d7fb9c4a8ee22e25941eee58d3866f9fd4fde6fbe1964ac274acd"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
