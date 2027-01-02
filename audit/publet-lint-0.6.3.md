---
package: publet-lint
version: 0.6.3
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: rust-crate-quality
commit: a6817e70c1258467919293839e8f3dbbf21c3ae6
last-release: publet-lint-v0.6.2
---

# Quality audit: publet-lint 0.6.3

Prepared by `pubrules audit prepare` at `ad53d48` plus uncommitted changes, against the Rust crate standard named above. publet-lint is a library. 0.6.3 is the version to release (`pubrel next --package publet-lint`), after `publet-lint-v0.6.2`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 12 rules that need judgement were then judged against `ad53d48`. That meant reading `git diff publet-lint-v0.6.2..HEAD -- crates/publet-lint`, the crate's one unreleased change record (`corpus/publets/pkg.publet-lint/unreleased/20261227T043500Z-documentation-pages.json`), and the repository files the rules' scopes name that changed since the tag (`SECURITY.md`, `README.md`, `ci.yml`, `fuzz/`, `tests/features/command_line.feature`). For everything the diff does not touch, 0.6.2's verdicts stand.

What 0.6.3 changes, in `src/lib.rs` only (`67a218a`): it adds the `_documentation` module, with `testing`, `supply_chain` and `security` pages rendered from `TESTING.md`, `SUPPLY-CHAIN.md` and `SECURITY.md`. That fixes most of 0.6.2's finding 19 (RS-DOC-01). The change record, `fixed`, says the documentation "has pages on how the crate is tested, how its supply chain is vouched for and how to report a vulnerability, as the other library crates have". That is true: the three pages are the three publet-graph has, and the packaged crate's docs render them. A patch release fits a change that adds no public API item. The module holds only empty submodules, and cargo-semver-checks runs through pubrel. `check`, `Finding` and `Term` did not change, and no test changed.

Nothing blocks the release. Seventeen findings fall short of the standard (1 to 17), all carried from 0.6.2. Three are worth considering (18 to 20), one of them new (20, no `changelog` page). No doc was changed by this audit. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§1.1 one sentence and an example** (`crates/publet-lint/src/lib.rs`). the crate docs have no runnable example before their first heading.
2. **§1.2 Overview** (`crates/publet-lint/src/lib.rs`). the crate docs have no Overview section.
3. **§1.4 Examples** (`crates/publet-lint/src/lib.rs`). the crate docs have no Examples section.
4. **§1.5 Why this crate?** (`crates/publet-lint/src/lib.rs`). the crate docs have no Why this crate? section.
5. **§1.6 Related crates** (`crates/publet-lint/src/lib.rs`). the crate docs have no Related crates section.
6. **§1.7 Crate features** (`crates/publet-lint/src/lib.rs`). the crate docs have no Crate features section.
7. **§1.8 Minimum Rust version** (`crates/publet-lint/src/lib.rs`). the crate docs have no Minimum Rust version section.
8. **§1.9 Versioning** (`crates/publet-lint/src/lib.rs`). the crate docs have no Versioning section.
9. **§1.3 a map of the page** (`crates/publet-lint/src/lib.rs`). no line before Examples links to the page's sections.
10. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `documentation` is not set.
11. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `keywords` is not set.
12. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `categories` is not set.
13. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). there is no explicit `include` list.
14. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `[package.metadata.docs.rs]` does not set `all-features = true`.
15. **§5.1 Cargo.toml** (`crates/publet-lint/Cargo.toml`). `[package.metadata.docs.rs]` rustdoc-args lack `--generate-link-to-definition`.
16. **§5.5 The crate has no README** (`crates/publet-lint/`). This is 0.6.2's finding 17, unchanged. The package ships none (`cargo package --list -p publet-lint`), so crates.io shows no README for publet-lint. The machine read the repository's `README.md`, which describes the whole of publet. The standard asks for a short README with a Documentation link, Usage, one example, Minimum Rust version and Security, and RS-DOC-02 asks that its examples run as doctests. publet-graph's `crates/publet-graph/README.md` and its `ReadmeDoctests` item are the pattern. This replaces the machine's two findings on `README.md` (no Usage, no Minimum Rust version).
17. **§3.4 No test says what it covers** (`crates/publet-lint/tests/atomicity.rs`). This is 0.6.2's finding 20, unchanged. None of the 13 tests has a `// covers:` comment, so `TESTING.md` says "0 items name the tests that cover them". Twelve of the 13 exercise `check` and can say `// covers: check`. The thirteenth, `nothing_here_compares_two_publets`, reads `src/lib.rs` as text and calls nothing.

## Worth considering

18. **§3.2 property tests** (`crates/publet-lint/Cargo.toml`). proptest is not a dev-dependency. This is 0.6.2's finding 22, unchanged. Two invariants would suit a property test: `check` returns for any string, including one whose lowercase form has a different length, and with `atomic` false its findings are a subset of those with `atomic` true.
19. **§10.1 Writing** (`crates/publet-lint/src/lib.rs:132`, `:303`). This is 0.6.2's finding 23, at lines moved by the new module. Two doc lines join two ideas with a semicolon: the example comment "The same content as a method is not two assertions; it is two steps.", and the private `is_identifier` docs.
20. **RS-DOC-01: `_documentation` has no `changelog` page** (`crates/publet-lint/src/lib.rs:33-46`). It renders `testing`, `supply_chain` and `security`, and the standard names `changelog` too. `crates/publet-lint/CHANGELOG.md` exists (pubrel writes it at each release) and ships in the package, since there is no `include` list. Adding `pub mod changelog {}` with `#[doc = include_str!("../CHANGELOG.md")]` closes it. publet-graph lacks the same page (its finding 25). `make doc` passes without it.

## Judged rules

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met, as not applicable, as in 0.6.2. The crate's one public function, `check`, returns `Vec<Finding>` and cannot fail. The new `_documentation` module adds no function.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-lint/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met, as not applicable. The crate's one public function, `check`, returns `Vec<Finding>` and cannot fail, so it has no `# Errors` section to write. A claim it flags is a `Finding`, not an error, which the crate root says (`lib.rs:3-6`). The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...". The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met, as in 0.6.2. The change adds no code that runs: `include_str!` reads its three files at compile time, and the build fails if one is missing. `check` and its helpers did not change, and `make lint` passes.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-lint/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. No public function can panic, so no `# Panics` section is needed. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` and warns on `missing_panics_doc`, and `cargo clippy -p publet-lint --all-targets --all-features -- -D warnings` passes. The two string slices in `mentions` (`lib.rs:223-224`) take their bounds from `match_indices` on the same string, so both fall on character boundaries. Every other index goes through `get` or `checked_sub` (`lib.rs:62`, `:242-245`, `:289-290`). The standard, section 2. Item documentation: **`# Panics`** wherever som...
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met, as in 0.6.2. `check` did not change. It makes a few linear passes over one claim's text, is not a traversal or a proof, and does not depend on the platform.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-lint/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `check` makes a few linear passes over one claim's text, and one more for each term the caller names. It is not a traversal or a proof, so a `# Complexity` section is not needed. Nothing depends on the platform: the checks are byte and `char` comparisons and `str::to_lowercase`, whose Unicode tables come with the Rust version, not the target. The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met, as in 0.6.2. The change adds no value with a size, index or length. The public types are as they were: `Finding` holds a `&'static str` and a `String`, and `Term` a `&str` and a `bool`.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-lint/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. The crate's public types carry no size, index or length: `Finding` holds a `&'static str` and a `String`, and `Term` a `&str` and a `bool`. The only `usize`s are private: `CONTENT_CEILING` and the counts `check` makes of the string in this machine's memory. The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine'...
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable, as in 0.6.2. publet-lint has no `testdata/` and no `tests/vectors.rs`. Its tests are heuristics that Section 5.7 asks for and does not define case by case, so no independent source exists to draw cases from. Nothing here changed.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering: finding 18, 0.6.2's finding 22. There are still no property tests, and the dev-dependencies did not change. The `command_line.feature` changes in scope rework the command-line tools' help scenarios, which run binaries such as `pub-lint` and test no item of this crate.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-lint/src/lib.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Worth considering: finding 22. There are no property tests. The crate's behaviour is a handful of text heuristics, and the example-based tests pin each edge case the code comments name. Two invariants would still suit a property test. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable, as in 0.6.2. No established crate implements Section 5.7's authoring tests, and the crate has no dev-dependencies.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short: finding 17, 0.6.2's finding 20. No test changed, and none has a `// covers:` comment, so there is still no claim to check. The new `_documentation` module has no test, and needs none: it holds no code.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-lint/src/lib.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short: finding 20. No test has a `// covers:` comment, so there is no claim to check. Read for this judgement: 12 of the 13 tests call `check`, and one reads the source. The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area. To judge: is the claim true? What the machine found: - 0 `// covers:` comments in all; spot-check that each test exercises what it claims
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met, as in 0.6.2. `check` still scans one claim's text for words and digits and builds no structure another function relies on, so it parses nothing. The change adds no entry point. `fuzz/` gained `domain_records` and `wire_unpack` since 0.6.2, neither of which concerns this crate.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short: finding 16, 0.6.2's finding 17. publet-lint still has no README, and its package ships none (`cargo package --list -p publet-lint`). The sections listed below are the repository's README, which describes all of publet and changed since 0.6.2 only in its own sections.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met, as in 0.6.2. `SECURITY.md` changed since 0.6.2. It gained supported-versions rows for publet-domain, publet-net and publet-store (publet-graph, publet-domain and publet-net now say "the latest 0.7.x"; publet-lint's row still says 0.6.x, right for 0.6.3), and links their `SUPPLY-CHAIN.md` files. Its fuzzing paragraph now names the domain records and the wire stream, whose targets exist. Its row for publet-lint, "the latest 0.6.x" with tags `publet-lint-vX.Y.Z`, is right for 0.6.3. It still says how to report privately (`SECURITY.md:3-12`), what is checked and when, and the five bugs fuzzing found. The machine matched each check to `ci.yml`, whose changes since the tag are pins (`rust-ci.yml` v0.86.0, pubrel v0.11.4), a `rules` functional target and the tool tag. The package now renders the file as `_documentation::security`, as well as shipping it.

Judged again after `c941d76` (Sustenaut/publet#237), which changed `.github/workflows/change-notes.yml` after the commit this report first audited: its `propose` job now installs the cargo-public-api that the pinned pubdep reads with, and may run for 30 minutes instead of 20. That job only reports the changes a pull request could record; it is `continue-on-error` and runs none of the checks `SECURITY.md` names (cargo deny, cargo vet, OSV-Scanner, fuzzing), which still run from `ci.yml` as stated. The nightly's move of `integrations.yml` to v0.30.1 is a pin. The verdict stands.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `crates/publet-lint/SECURITY.md:35`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:40`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:44`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:47`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:47`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:47`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:74`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-lint/SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met, apart from finding 19, as in 0.6.2. The new `_documentation` docs (`src/lib.rs:26-45`) are plain and specific, one idea to a sentence, and say why the pages are rendered there ("so it is versioned with the crate"). The `//` comment on `#[allow(clippy::doc_markdown)]` says why the lint is allowed. The README lines listed below belong to the repository README, which is outside this crate. `SECURITY.md`'s new sentences are plain, and its old semicolon on pubsign's fuzzing is now two sentences. The two semicolons of finding 19 remain at `src/lib.rs:132` and `:303`.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.2, so to judge again: `README.md`, `SECURITY.md`, `crates/publet-lint/SECURITY.md`, `crates/publet-lint/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met, apart from finding 23. The README lines listed below belong to the repository README, which is outside this crate. The crate's own docs say what each test does and why, name Section 5.7, Section 4.5 and Appendix B.6, and use no "simply", "just" or marketing words. Two claims were checked against the specification: Section 5.7 forbids deduplication by content similarity (`specification.md:740`), and the 4096-byte content ceiling is Section 4.5's (`:512`). The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "ju...
- `README.md:28`: two ideas joined by a semicolon
- `README.md:31`: two ideas joined by a semicolon
- `README.md:33`: two ideas joined by a semicolon
- `README.md:36`: two ideas joined by a semicolon
- `README.md:284`: two ideas joined by a semicolon
- `README.md:293`: two ideas joined by a semicolon
- `README.md:317`: two ideas joined by a semicolon
- `README.md:322`: two ideas joined by a semicolon
- `README.md:333`: two ideas joined by a semicolon
- `README.md:334`: two ideas joined by a semicolon
- `README.md:339`: two ideas joined by a semicolon
- `README.md:368`: two ideas joined by a semicolon
- `README.md:385`: two ideas joined by a semicolon
- `README.md:392`: two ideas joined by a semicolon
- `README.md:429`: two ideas joined by a semicolon
- `README.md:435`: two ideas joined by a semicolon
- `README.md:447`: two ideas joined by a semicolon
- `README.md:458`: two ideas joined by a semicolon
- `README.md:576`: two ideas joined by a semicolon
- `README.md:585`: two ideas joined by a semicolon
- and 4 more
<!-- /rule -->

## Carried from 0.6.2

None: every rule left for review changed, or what it depends on did.

## Sections met

- **RS-DOC-01, fixed in this release apart from finding 20 (was 0.6.2's finding 19).** `src/lib.rs:26-46` adds `_documentation` with `testing`, `supply_chain` and `security`, each an `include_str!` of a file the package ships. `make doc` passes, and the docs.rs build renders the three pages.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** the crate has no error type.
- **§2, hidden setup:** no example hides a setup line.
- **§2.3 `# Errors`, §2.4 `# Panics`, §2.5 domain sections, §2.7 word size, §3.1 test vectors, §3.3 oracles, §4.1 fuzzing, §7.1 `SECURITY.md`:** met (see Judged rules).
- **RS-DOC-04, an example for every public function:** 1 of 1, by `make doc-coverage-check`, and `TESTING.md` is current.
- **RS-VER-01:** one `fixed` record, which adds no API, makes this 0.6.3. `rust-version` stays 1.88, and `make msrv` builds the crate on it.
- **§5, include:** met only because there is nothing to check: there is no `include` list (finding 13).
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings. Run again for this judgement from `cargo package --no-verify -p publet-lint`, unpacked outside the repository. publet-lint has no dependencies, so the packaged lock builds as is.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 3 items, 1 functions, 0 hidden setup line(s) |
| `cargo doc -p publet-lint --no-deps` | pass |
| `cargo clippy -p publet-lint --all-targets` | pass |
| `cargo test --doc -p publet-lint` | pass (1 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-lint` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.88 check --locked -p publet-lint` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement:** `cargo test --doc -p publet-lint` | pass (1 doctest) |
| `make lint`, `make doc`, `make msrv` | pass |
| `make doc-coverage-check`, `make supply-chain-check`, `make vectors-check` | pass |
| docs.rs build, from `cargo package --no-verify -p publet-lint` unpacked in a scratch directory | pass, no warnings |
| `cargo publish --dry-run --locked --allow-dirty -p publet-lint -p publet-graph` (`CARGO_TARGET_DIR=target/publish-check`) | pass |
| `cargo package --list -p publet-lint` | 11 files: `CHANGELOG.md`, `LICENSE`, `SECURITY.md`, `SUPPLY-CHAIN.md`, `TESTING.md`, `src/lib.rs`, `tests/atomicity.rs` and Cargo's own. No `README.md` (finding 16). |
| `cargo info publet-lint` | crates.io has 0.6.2, `rust-version` 1.88 |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "a6817e70c1258467919293839e8f3dbbf21c3ae6",
 "files": {
  "each:docs": {
   "README.md": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da",
   "SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9",
   "crates/publet-lint/SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-lint/src/lib.rs": "78bdfe7925e37e97c9385dd3dc65b2965071f688601159bed20cd9db46397008"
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
    "tests": "b23f0ae00da1797c9a42afe98a40df0a061da6355b84a75a3f5ff91d2ef324b1"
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
    "tests": "b23f0ae00da1797c9a42afe98a40df0a061da6355b84a75a3f5ff91d2ef324b1"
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
   "parts": {
    "crate-docs": "63545b278bb21074e6757f4078b58fbb892f2025791d6ce0c355ebec735b5889",
    "readme": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "07af7c2d013f21f16bf2d7158a06d4b906416b02ed1244f4150a29fa8e50554c",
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
