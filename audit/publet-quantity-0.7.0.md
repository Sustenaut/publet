---
package: publet-quantity
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: 945a614496d95aa109bca4ea85c768cb287ef450
last-release: none
---

# Quality audit: publet-quantity 0.7.0

Prepared by `pubrules audit prepare` at `945a614` plus uncommitted changes, against the Rust crate standard named above. publet-quantity is a library. 0.7.0 is the version to release (`pubrel next --package publet-quantity`), after no earlier release.

The header says "last-release: none", but crates.io has publet-quantity 0.6.1, released with the rest of the publet family and never audited. No diff against 0.6.1 was read: every rule was judged against the crate as it is.

Why this release: 0.6.1 on crates.io builds on publet-graph 0.6, and its public `check` takes publet-graph's `Graph` and `ProseClaim`. publet-cli 0.11 passes publet-graph 0.7 types to it, so it cannot be packaged against 0.6.1. 0.7.0 is the same code on publet-graph 0.7. A public dependency's breaking bump is a breaking change, so the second number rises. publet-graph 0.7.0 is already on crates.io (`cargo info publet-graph`), so the packaged crate builds on its own, and no finding depends on release order.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 12 rules that need judgement were then judged by Claude. That meant reading the crate's `src/lib.rs`, `TESTING.md` and `Cargo.toml`, the repository's `README.md`, `SECURITY.md`, `Makefile`, `release.json` and `fuzz/`, the scenarios that exercise the crate through `pub` (`tests/features/conformance/quantities.feature`, `singulars.feature`), its one caller (`porcelain/src/compose.rs:290-310`), the specification's Section 5.9, and the pinned pubunit 0.1.0's sources and `SECURITY.md`, and running the checks listed at the end.

The first prepare found that none of the three public functions had an example (3 findings, blocking). Each now has one, and writing them corrected two docs (see Sections met). No finding blocks the release. Twenty-four fall short, most of them because the crate has never been brought into the repository's published set: it has no README, licence file, `SUPPLY-CHAIN.md`, `_documentation` module, `SECURITY.md` row or semver check, and is not in the Makefile's `PUBLISHED`. Each is for a person to decide, since each changes something other than doc comments. This file should be committed with the release's changes.

## Blocks a release

None. The first prepare's three RS-DOC-04 findings are fixed: see Sections met.

## Falls short of the standard

1. **§1.1 one sentence and an example** (`crates/publet-quantity/src/lib.rs`). the crate docs have no runnable example before their first heading.
2. **§1.2 Overview** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Overview section.
3. **§1.4 Examples** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Examples section.
4. **§1.5 Why this crate?** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Why this crate? section.
5. **§1.6 Related crates** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Related crates section.
6. **§1.7 Crate features** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Crate features section.
7. **§1.8 Minimum Rust version** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Minimum Rust version section.
8. **§1.9 Versioning** (`crates/publet-quantity/src/lib.rs`). the crate docs have no Versioning section.
9. **§1.3 a map of the page** (`crates/publet-quantity/src/lib.rs`). no line before Examples links to the page's sections.
10. **§5.1 Cargo.toml** (`crates/publet-quantity/Cargo.toml`). `documentation` is not set.
11. **§5.1 Cargo.toml** (`crates/publet-quantity/Cargo.toml`). `keywords` is not set.
12. **§5.1 Cargo.toml** (`crates/publet-quantity/Cargo.toml`). `categories` is not set.
13. **§5.1 Cargo.toml** (`crates/publet-quantity/Cargo.toml`). there is no explicit `include` list.
14. **§5.1 Cargo.toml** (`crates/publet-quantity/Cargo.toml`). `[package.metadata.docs.rs]` does not set `all-features = true`.
15. **§5.1 Cargo.toml** (`crates/publet-quantity/Cargo.toml`). `[package.metadata.docs.rs]` rustdoc-args lack `--generate-link-to-definition`.
16. **§5.5 The crate has no README** (`crates/publet-quantity/`). `cargo package --list -p publet-quantity` ships none, so crates.io shows no README for publet-quantity. The machine read the repository's `README.md`, which describes the whole of publet and is not this crate's README. The standard asks for a short README with a Documentation link, Usage, one example, Minimum Rust version and Security. RS-DOC-02 asks that its example run as a doctest. This replaces the machine's two findings on `README.md`.
17. **RS-DOC-01: there is no `_documentation` module** (`crates/publet-quantity/src/lib.rs`). docs.rs renders no `testing`, `supply_chain`, `security` or `changelog` page for the crate. The package ships `TESTING.md`, but nothing includes it. `make doc` and `pubrules sync --check` pass because neither treats publet-quantity as a published library.
18. **RS-SUP-02: there is no `SUPPLY-CHAIN.md`, and the make targets do not check the crate** (`Makefile:94`). `PUBLISHED` names seven crates and not publet-quantity, so `make supply-chain-check`, `make publish-check`, `make doc-coverage-check` and `make msrv` leave it out. Each passed in this audit only because it was run for this crate by hand or by the prepare. No record lists publet-quantity's own dependency tree.
19. **RS-PKG-01: the package ships no licence file** (`crates/publet-quantity/Cargo.toml`). `license` is Apache-2.0, from the workspace, but `cargo package --list -p publet-quantity` lists six files and no `LICENSE`. publet-graph and publet-net ship their own (`crates/publet-graph/LICENSE`).
20. **RS-VER-03: the public API is not checked against the last release** (`release.json:140`). publet-quantity's entry has no `"semver-checks": true`, which the libraries released with cargo-semver-checks have. So pubrel does not compare 0.7.0's API with 0.6.1's. A person decides whether to turn it on.
21. **§3.2 There are no property tests** (`crates/publet-quantity/Cargo.toml`: no dev-dependencies). The crate states invariants that suit them. `Problem::rejects` says an unavailable or unknown definition leaves a value unchecked, never passed, whatever else the claim holds. The private `ordered` puts each unit after the units its definition uses, in whatever order the closure gives them. The private `is_decimal` reads Section 4.1's decimal strings. The machine put this under Worth considering. It is judged to fall short, as it was for publet-graph, since the crate states these invariants and tests none over many inputs.
22. **§3.4 The crate has no tests of its own** (`crates/publet-quantity/`). There is no `tests/` and no `#[cfg(test)]` module, so there is no `// covers:` comment to check, and `TESTING.md` names no test for any item. What tests its behaviour is the conformance suite, through `pub`. `quantities.feature` has 20 scenarios and `singulars.feature` 9. The one spot-checked, "Units in a system this build does not implement are left unchecked, not passed" (`quantities.feature:173-177`), composes a claim under an "SI 9" system and expects success with "unchecked" on stderr, which is `Problem::UnknownSystem`'s message through `compose.rs:299-312`. The three new doctests now cover `check`, `system` and `Problem::rejects` directly.
23. **§4.1 No fuzz target reaches `check`** (`fuzz/fuzz_targets/`). `check` verifies what any author's claim says: its units, kinds, quantity cells and concept codes. The parsers it calls are fuzzed. `Cid` parsing is fuzzed by `cid_parse`, a claim's `defines` by `defines_parse`, and objects by `object_parse`. pubunit 0.1.0's `SECURITY.md:59-61` says its unit parser, number reader and definitions reader are fuzzed in its repository. But no target runs what this crate adds over a claim: `is_decimal`, `fraction_at_most_one`, `ordered`, `symbols`, or the definitions JSON it builds for pubunit.
24. **§7.1 `SECURITY.md` has no row for publet-quantity** (`SECURITY.md:18-27`). The supported-versions table lists publet-cli, publet-core, publet-algorithms, publet-graph, publet-lint, publet-domain, publet-store and publet-net. A reader cannot tell which publet-quantity releases get fixes. Which releases are supported is a policy for a person to choose. The rows for the other libraries from publet-graph on say "the latest 0.y.x".

## Worth considering

25. **The crate root is a `//!` block** (`crates/publet-quantity/src/lib.rs:1-15`). Section 1 asks for the crate root to be written as a `/*! ... */` block. The sections it lacks are findings 1 to 9. Writing them would be the time to change the form.
26. **`check` builds a pubunit registry on every call** (`crates/publet-quantity/src/lib.rs`, `registry`). It reads UCUM's table and every definition in the closure again for each claim checked. Its one caller checks one claim per `pub compose`, so it costs nothing there. A caller that checks a whole corpus would pay it per claim. Its docs now state the cost (§2.5). Caching the registry by the closure's definitions is a code change.

## Judged rules

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met, as not applicable. No public function returns a `Result`. `check` returns what it finds as values of `Problem`, each of whose variants says when it is given. `check`'s docs now list what it checks, and say that what cites a claim the graph does not hold is reported as `Problem::Unavailable`.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. Nothing can panic, so there is no section. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and clippy passes. The only arithmetic is on a row's index from `enumerate`. The private `ordered` loop ends: each pass places at least one unit or stops. The private `symbols` recurses over a parsed unit, whose nesting pubunit 0.1.0 bounds (`MAX_DEPTH`, `expr.rs:10`). A fraction is read as pubunit's `Rational`, a big integer pair that does not overflow.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met, after this review. `check` walks a traversal: it reads the `depends` closure of each claim the checked claim lists, with `Graph::depends_closure`, and then builds a pubunit registry from what that closure defines. Its docs now have a `# Complexity` section that says so, and that a claim two dependencies share is read once for each. Nothing depends on the platform: no floating point, and identifiers are strings.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. `Problem::Keys::row` and `Problem::Value::row` are `usize`. Each is the index of a row of a table already held in memory, from `enumerate`, as publet-graph's `Data::about` returns it. No public item takes or returns a size or length read from the wire.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. The crate has no `testdata/` and claims no independent source. What it checks is defined only by the publet specification, Section 5.9. Reading UCUM is pubunit's work, not this crate's.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Falls short (finding 21). There are no property tests, and the crate states invariants that suit them.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements Section 5.9's checks. pubunit is the UCUM implementation the crate builds on, not another implementation of the same rules.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short (finding 22). The crate has no tests of its own, so there is no claim to check. The conformance scenarios test it through `pub`. The one spot-checked does what it says.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short (finding 23). `check` verifies outside content and no fuzz target reaches it. The parsers it calls are fuzzed here or in pubunit.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short (finding 16). The crate has no README. The machine read the repository's, which describes the whole of publet.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Falls short (finding 24). `SECURITY.md` says how to report privately, which checks run on each pull request, nightly and at each release, and the bugs fuzzing found. It has no row for publet-quantity. The package does not ship `SECURITY.md` itself, as it ships no README (finding 16).

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `SECURITY.md:36`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:41`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:45`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:48`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:48`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:48`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:75`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:76`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:86`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met, after this review. The machine's hits are all in the repository's `README.md`, not in this crate's docs. The crate's own docs had two sentences carrying two ideas. The crate root's second paragraph joined the pin, the system and the refusal with a colon. The private `registry` joined two ideas with a semicolon. Each is split. `Problem::rejects` said "the rest are reported" without saying which. It now names the four problems that do not reject, and why. The root names the sections of the specification it implements. Nothing planned is written as done.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- `README.md:28`: two ideas joined by a semicolon
- `README.md:31`: two ideas joined by a semicolon
- `README.md:33`: two ideas joined by a semicolon
- `README.md:36`: two ideas joined by a semicolon
- `README.md:285`: two ideas joined by a semicolon
- `README.md:294`: two ideas joined by a semicolon
- `README.md:318`: two ideas joined by a semicolon
- `README.md:323`: two ideas joined by a semicolon
- `README.md:334`: two ideas joined by a semicolon
- `README.md:335`: two ideas joined by a semicolon
- `README.md:340`: two ideas joined by a semicolon
- `README.md:369`: two ideas joined by a semicolon
- `README.md:386`: two ideas joined by a semicolon
- `README.md:393`: two ideas joined by a semicolon
- `README.md:430`: two ideas joined by a semicolon
- `README.md:436`: two ideas joined by a semicolon
- `README.md:448`: two ideas joined by a semicolon
- `README.md:459`: two ideas joined by a semicolon
- `README.md:577`: two ideas joined by a semicolon
- `README.md:586`: two ideas joined by a semicolon
- and 4 more
<!-- /rule -->

## Sections met

- **Fixed before release (were 3 findings, blocking): RS-DOC-04.** `Problem::rejects`, `system` and `check` (`crates/publet-quantity/src/lib.rs:153`, `:252`, `:260` at `945a614`) had no example. Each now has one. `rejects` shows a malformed unit rejecting and an undefined one not. `system` shows the pinned pubunit's UCUM 2.2. `check` builds a graph the way publet-graph's examples do, with visible `insert` and `measured` helpers, and shows a unit that passes, one that does not parse (`Problem::Unit`, rejecting), and one with no units system named (`Problem::Undefined`, reported). `cargo test -p publet-quantity --doc` runs 3, and all pass. `crates/publet-quantity/TESTING.md`, regenerated with `.venv/bin/pubrules doc-coverage publet-quantity`, says 3 of 3, and `--check` passes.
- **Docs corrected with the examples.** `check` said that a claim without a table has nothing to check. It also checks concept codes, singulars and an edition's families, with or without a table. It now lists what it checks, with the sections, says what happens to what it cannot see, and has a `# Complexity` section (§2.5). `system` says that only a `system` claim naming it is checked. `Problem::rejects` names the four problems that do not reject. The crate root's second paragraph and the private `registry`'s docs are split (§10.1).
- **RS-PKG-01, `make publish-check`:** `cargo publish --dry-run --locked -p publet-quantity` passes, against crates.io's publet-graph 0.7.0. It passes by hand only (finding 18). The package ships no licence file (finding 19).
- **§5.4 docs.rs build:** built from `cargo package --no-verify -p publet-quantity`, unpacked outside the repository, on nightly with docs.rs's flags, against crates.io's publet-graph 0.7.0: no warnings.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, hidden setup:** no example hides a setup line. `check`'s helpers are visible.
- **§2, error types:** `Problem` is `#[non_exhaustive]`, and each variant and field is documented.
- **§1.8 and §6, MSRV:** `cargo +1.98 check --locked -p publet-quantity` passes on the workspace's `rust-version`, 1.98. The crate docs do not state it (finding 7).
- **§5, include:** there is no `include` list to anchor (finding 13).
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`. It does not package publet-quantity (finding 18).
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 4 items, 3 functions, 0 hidden setup line(s) |
| `cargo doc -p publet-quantity --no-deps` | pass |
| `cargo clippy -p publet-quantity --all-targets` | pass |
| `cargo test --doc -p publet-quantity` | pass (3 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-quantity` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p publet-quantity` (MSRV) | pass |
| `make doc-coverage-check` (the `PUBLISHED` crates, `Makefile:94`, not publet-quantity) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (the `PUBLISHED` crates, not publet-quantity) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement:** `cargo package --no-verify -p publet-quantity`, unpacked outside the repository, then `cargo +nightly doc --no-deps --all-features` with docs.rs's flags | pass, no warnings, against crates.io's publet-graph 0.7.0 |
| `cargo test -p publet-quantity --doc` | pass: 3 doctests |
| `cargo clippy -p publet-quantity --all-targets -- -D warnings` | pass |
| `make lint`, `make doc` | pass |
| `.venv/bin/pubrules doc-coverage --check publet-quantity` | fail before this review (0 of 3); pass after regenerating `TESTING.md` |
| `cargo package --list -p publet-quantity` | 6 files: `Cargo.toml`, `Cargo.toml.orig`, `Cargo.lock`, `TESTING.md`, `src/lib.rs`, `.cargo_vcs_info.json`; no `LICENSE`, `README.md`, `SUPPLY-CHAIN.md` or `SECURITY.md` (findings 16, 18, 19) |
| `cargo info publet-quantity`, `publet-graph`, `pubunit` (crates.io) | 0.6.1, 0.7.0, 0.1.0 |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **`.venv/bin/pubrules supply-chain --check publet-quantity`:** there is no `SUPPLY-CHAIN.md` to check (finding 18).

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "945a614496d95aa109bca4ea85c768cb287ef450",
 "files": {
  "each:docs": {
   "README.md": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da",
   "SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-quantity/src/lib.rs": "252d9ae2399f3576cef9140f11c7312d2f22f90ef001b0485e2ce89d7884aea2"
  }
 },
 "package": "publet-quantity",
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
    "tests": "ebc9e99fb779c7fc0d83dc97863018dba105ad4d4ffac0379dade1b7d01a0265"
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
    "tests": "ebc9e99fb779c7fc0d83dc97863018dba105ad4d4ffac0379dade1b7d01a0265"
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
    "crate-docs": "1d07885062a87f983266f3a6bcfafb920b82ebe5cdc3e1eeb966387353499664",
    "readme": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "48755b82f9282b54ea081351842a3a1aab048a393e8cf3c39278d372d08ffc1c",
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
