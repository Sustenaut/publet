---
package: pub-sign
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: rust-crate-quality
commit: 269b8c476af3b4b87524575b6688d98592ca5c5e
last-release: pub-sign-v0.6.2
---

# Quality audit: pub-sign 0.7.0

**Moved from 0.6.2 to 0.7.0.** pub-sign 0.6.2 was released by publet#163 while these changes were judged, so they release as 0.7.0, after `pub-sign-v0.6.2`. What changed since `pub-sign-v0.6.2` is exactly the Ed25519 follow-ups this report judged again (the notes "Judged again after 3d617be"); the verdicts below were made on that diff and stand. `make publish-check` for pub-sign now fails on `publet_core::sign_legacy_ed25519`, which publet-core 0.3.1 adds and crates.io does not have yet: it passes once publet-core 0.3.1 is published, which the release order (publet-core first, the workspace pinning 0.4.0) provides. Publish publet-core 0.3.1 before pub-sign 0.7.0. This is recorded under Sections met, not as a blocker.


Prepared by `pubrules audit prepare` at `3d617be` plus uncommitted changes, against the Rust crate standard named above. pub-sign is a command-line tool (binary only): section 9 applies. 0.6.2 is the version to release (`pubrel next --package pub-sign`), after no earlier release.

Every rule a machine can decide is decided below, each finding with its file and line. 15 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package pub-sign` drafts those verdicts for that review. This file should be committed with the release's changes.

Judged again after 3d617be, for the Ed25519 follow-ups (`63ab820`, recorded in `da69b1a`): the 12 rules whose scope changed are judged again below, each with a note. The follow-ups change what `pub-sign` does for two inputs, but its change row says they do not. That finding blocked the release; the change rows now record both changes (`changed` and `security`), so nothing blocks.

## Blocks a release

None. The finding that blocked when this report was judged again (§9.3, a change recorded as `internal`) is fixed: see Sections met.

## Falls short of the standard

2. **§9.1 README** (`README.md`). the README has no why this tool section.
3. **§9.1 README** (`README.md`). the README has no related tools section.
4. **§9.1 README** (`README.md`). the README has no installation section.
5. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
6. **§10.1 Writing** (`README.md`). README paragraphs join two ideas with a semicolon (the lines under §10.1 below), as at publet-cli 0.6.1.

## Worth considering

7. **§3.2 property tests** (`bin/pub-sign/Cargo.toml`). proptest is not a dev-dependency.
8. **§9.2 module docs**. 7 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review.

## Needs review

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met. The program has no vectors of its own. The workspace's `vectors/` (RFC 4648 identifiers, canonical CBOR, signing messages) are checked by `make vectors-check`, which passes (Checks run). It is one of the binaries the conformance suite drives (`conformance/README.md`): its scenarios state exact bytes and exit codes that any implementation must produce, written from the specification, not from this code.

Judged again after 3d617be, for the Ed25519 follow-ups: still met. The only change to the vectors' test is that `crates/publet-core/tests/vectors.rs` makes the RFC 8032 signatures with `sign_legacy_ed25519` instead of `sign`. The vectors are unchanged. `cargo test -p publet-core --test vectors` passes at `HEAD` (6 tests), so the independent Ed25519 signatures also pass `verify_strict`.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering (the §3.2 finding above): the program has no property tests of its own. It is a thin command line over `publet-core`, and `publet-core` has property tests for the logic it calls.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged. The change to `bin/pub-sign/src/main.rs` picks the signing function by algorithm. It adds no invariant a property test would cover. The finding stays under Worth considering.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Not applicable: no established tool implements this program. The Gherkin suite is the outside check: it drives the binary only through `PUBLET_BIN_DIR`, so a second implementation is compared with this one on the same scenarios.

Judged again after 3d617be, for the Ed25519 follow-ups: still not applicable to the program. The new scenarios (`tests/features/porcelain/attest.feature`, `tests/steps/test_attest.py`) test `pub read`, not `pub-sign`. Strict Ed25519 verification is now pubsign's rule too. publet-core's unit test `verify_refuses_a_small_order_ed25519_key` checks the two agree on a small-order key.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Nothing to judge: the program has no Rust tests. Its tests are the Gherkin scenarios (§9.4).

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged. `bin/pub-sign/src/main.rs` still has no tests and no `// covers:` comments.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. It reads object bytes, through `Object::parse` (fuzzed by `object_parse`), and a key and signature as hexadecimal text through its own `from_hex` (`bin/pub-sign/src/main.rs:119`), which no target fuzzes. Signatures are checked by `publet_core`, which `signature_verify` fuzzes for Ed25519 and pubsign fuzzes for ML-DSA-87. `from_hex` is a few lines over `u8::from_str_radix`, and the key is the person's own, so it is worth a target only if keys ever come from elsewhere. Judged again after a7f9028: `signature_verify` now also checks ML-DSA-87 signatures and calls `attach`, so the signatures pub-sign checks through `publet_core::verify` are fuzzed with both algorithms. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: still met. `from_hex` is unchanged, now at `bin/pub-sign/src/main.rs:121`. The program reads nothing new from outside. `fuzz/fuzz_targets/signature_verify.rs` calls `publet_core::verify` and is unchanged, so it now fuzzes the `verify_strict` path.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Not applicable as written: a program has no crate docs for its README to differ from. Its documentation is the repository README and its `--help`, judged under §9.1 and §9.5.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. The repository's `SECURITY.md` gives private reporting, what is checked and when (cargo deny, cargo vet and OSV-Scanner in ci.yml on pull requests, pushes and a schedule), that `unsafe` is forbidden, what is fuzzed, what is not yet (`publet_net::wire::unpack`), and the four bugs fuzzing found. Judged again after a7f9028: SECURITY.md now says signature checking is fuzzed with both algorithms and lists five fuzzing finds, the `cid_parse` spare character among them, which is true (`fuzz/regressions/cid_parse/spare-character`). The verdict stands.

Judged again after `1f8a505` (nightly #180 and the pubrules 0.66.2/0.67.0 moves): unchanged. Since `3a6df5e` publet's own workflow files changed only in pins: `ci.yml` calls pubrules' `rust-ci.yml` at v0.67.0 (was v0.65.1) and passes the plan's new `release` block (`records`/`versions` globs); the release workflow moved to pubrel v0.10.2 and the integrations scan to v0.27.11. The workflows `rust-ci.yml` calls moved with it: `job-tested.yml` (pubrules#399, `fa890fb`) now treats a release pull request's commit, one that changes only release records, non-code files and manifest version lines, as already tested, so the jobs publet's plan marks `untested` (gates with cargo deny and cargo vet, OSV-Scanner, and fuzz on push) take the merge base's run for that commit instead of running again. The verdict stands: such a commit has the same code and the same dependency set as its merge base, whose run did check them; every other pull request and push to `main` runs these checks as before, the merge queue still runs fuzz, and the nightly schedule runs all of them. `pubrules audit prepare` at `1f8a505` still matches each check `SECURITY.md` names to `ci.yml` on the same events.

Judged again after `8311ee0`: unchanged. That commit adds supported-versions rows for publet-graph and publet-lint (the latest 0.6.x), links their `SUPPLY-CHAIN.md` files, and names `publet_graph::attest::Attested::read` by its real path; nothing this package's verdict rests on changed.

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
- `SECURITY.md:69`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:70`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.1 review -->
### §9.1 Its documentation is its README and its `--help`

Verdict: Falls short (the §9.1 README findings above): the repository README has no Why this tool, Related tools, Installation or Minimum Rust version heading, as publet-cli's 0.6.1 audit found. The README does not name `pub-sign`; its `--help` (39 lines) is its documentation: summary, usage, examples first, every option and the exit table.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged. `--help` and `--describe` print the same bytes at `3d617be` and `HEAD` (compared with `diff`). The README is unchanged. Both stay true: `--legacy` still signs and generates with Ed25519, and `--alg=ed25519` still verifies a legacy signature. Neither says which edge cases are refused, so neither became false. The README findings stand.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Guards | Status | Licence
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Worth considering (the §9.2 finding above): private items without docs, listed by the machine. The module docs say what the program does.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged. The new code in `run_sign` has a comment saying why `--legacy` is checked first. The module docs ("An Ed25519 signature still verifies with `--alg=ed25519`") stay true of any signature an RFC 8032 signer makes. The same 7 functions lack docs, now lower in the file. The line numbers below were found again at `HEAD`.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- `bin/pub-sign/src/main.rs:113`: missing documentation for a function
- `bin/pub-sign/src/main.rs:121`: missing documentation for a function
- `bin/pub-sign/src/main.rs:150`: missing documentation for a function
- `bin/pub-sign/src/main.rs:170`: missing documentation for a function
- `bin/pub-sign/src/main.rs:197`: missing documentation for a function
- `bin/pub-sign/src/main.rs:223`: missing documentation for a function
- `bin/pub-sign/src/main.rs:253`: missing documentation for a function
<!-- /rule -->

<!-- rule 9.3 review -->
### §9.3 Its versioned interface is what users depend on

Verdict: Met. When judged again it was not met (finding 1, now under Sections met): the follow-ups' change row said `internal`; the rows now record them as `changed` and `security`. Its versioned interface is its command line as `--describe` prints it, its stdout bytes and its exit codes. This release changes the command line and exit codes, and the `changed` row records it (`20261218T090000Z-command-line-rules.json`): "Follows the pub* command-line rules through publet-args: -h/--help on stdout, -V/--version as one line, --describe (pubcli.describe/1), the common options -q, -v, -d, --no-input and --no-color, options as --name VALUE or...". The exit table is in the README and `conformance/README.md`.

Judged again after 3d617be, for the Ed25519 follow-ups: not met. The follow-ups change the exit code and output for two inputs, from 0 to 1. One is an empty `--purpose` with `--legacy --sign`. The other is an Ed25519 signature that only the lax check accepts, with `--verify --alg=ed25519`. The row records them as `internal` and says "what it does is unchanged". The options, `--help` and `--describe` are unchanged. This is met once the row is replaced as finding 1 says.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Met. Traced by running all 750 scenarios through wrappers that log each program run: 31 scenarios run `pub-sign`, 27 of them outside `command_line.feature` (attest, conformance, families, kms, mldsa).

Judged again after 3d617be, for the Ed25519 follow-ups: met. The 12 `mldsa` scenarios pass against the `HEAD` build (`pytest -k mldsa` with `PUBLET_BIN_DIR=target/debug`). They include signing and verifying a legacy Ed25519 signature through `pub-sign`. No scenario covers the two new refusals, an empty purpose with `--legacy` and a small-order Ed25519 signature. publet-core's unit tests cover both.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met. `--help` exits 0 and prints 39 lines on stdout: summary, usage, examples first, the options and the exit table. publet-args builds it from `PROGRAM`, which is why the machine found no usage string to compare. This release changes it from the 0.6.1 text (common options, `--describe`, the exit table), and the `changed` row records that.

Judged again after 3d617be, for the Ed25519 follow-ups: met. The usage text is unchanged. `--help` prints the same 39 lines on stdout at `3d617be` and `HEAD`, and exits 0. Every line stays true of the new behaviour.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub-sign --help` exits 0 and prints 39 lines to stdout, nothing to stderr
- no USAGE or HELP string constant in the sources, so the usage text was not compared with the last release: read `--help`
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Nothing to judge: no Rust tests in the program.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged. The program still has no Rust tests.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.8 review -->
### §9.8 Related tools

Verdict: Nothing to judge: the README names no related tools (the §9.1 finding above).

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short (finding added above), as at publet-cli 0.6.1: README paragraphs join two ideas with a semicolon (the lines the machine lists). The program's own text (module docs and its help in `PROGRAM`) is plain, one idea per sentence. Judged again after a7f9028: the sentences SECURITY.md gained are plain; the one joining two ideas with a semicolon ("pubsign ... fuzzes the algorithm itself; publet's target reaches ...") is of the kind this finding already names. The verdict stands.

Judged again after `8311ee0`: unchanged. The new `SECURITY.md` lines are two table rows, two links and a corrected module path: plain, with no semicolons joining ideas.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged. The README is unchanged. The one new comment in `run_sign` is plain. The finding stands.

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
- `README.md:562`: two ideas joined by a semicolon
- `README.md:571`: two ideas joined by a semicolon
- and 4 more
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-core 0.3.1 is published.** The prepare for this version found `cargo publish --dry-run -p pub-sign` failing with `error[E0432]: unresolved import publet_core::sign_legacy_ed25519`: the dry run builds against publet-core from crates.io, where 0.3.0 lacks it. The release cuts publet-core 0.3.1 first and pins it in the workspace; publish publet-core 0.3.1 to crates.io before pub-sign.
- **Fixed before release (was finding 1, blocking, §9.3).** The `internal` row is replaced by two: `changed`, "--legacy --sign refuses an empty --purpose and exits 1, as signing with ML-DSA-87 already did", and `security`, "--verify --alg=ed25519 checks with verify_strict, as pubsign does, so a signature by a small-order key, which verified before, now fails with exit 1". What the finding said:
  1. **§9.3 versioned interface: a change to it recorded as `internal`, with a false claim** (`corpus/publets/pkg.pub-sign/unreleased/20261218T151203Z-legacy-signs-through-publet-core-s-sign.json`). The row says "what it does is unchanged". The standard asks that a change to a tool's exit codes or output be recorded as `changed` or `removed`. The CHANGELOG generated from this row would state something false. Two inputs now give a different result. Both were run against `pub-sign` built at `3d617be` and at `HEAD`:
     - `pub-sign --legacy --sign --purpose "" --key HEX` signed and exited 0 at `3d617be`. It now prints "sign request: bad request: purpose is empty" on stderr and exits 1 (`sign_legacy_ed25519` in `crates/publet-core/src/sig.rs`).
     - `pub-sign --verify --alg=ed25519` now checks with `verify_strict`. A small-order key (the identity point: `01`, then 31 zero bytes) with the signature R = identity, S = 0 printed "ok p" and exited 0 at `3d617be`. It now prints "signature does not verify" and exits 1.

     The fix is in the change rows, not the code. Replace the `internal` row with a `changed` row for the empty purpose and a `security` row for strict verification. publet-core records the same two changes as `changed` and `security`. With that done this finding is met, and `blocking` can return to 0.
- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pub-sign --no-deps` | pass |
| `cargo clippy -p pub-sign --all-targets` | pass |
| `cargo clippy -p pub-sign -- -W clippy::missing_docs_in_private_items` | 7 undocumented private item(s) |
| `pub-sign --help` | exit 0 |
| `cargo publish --dry-run --locked -p pub-sign` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p pub-sign` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| Re-judgement at `HEAD` (`da69b1a`): `cargo build -p pub-sign`, and `pub-sign` at `3d617be` built from `git archive` | both build |
| `pub-sign --legacy --sign --purpose ""` at `3d617be` / `HEAD` | exit 0, a signature / exit 1, "purpose is empty" |
| `pub-sign --verify --alg=ed25519` with a small-order key and signature, at `3d617be` / `HEAD` | exit 0, "ok p" / exit 1 |
| `diff` of `--help` and of `--describe`, `3d617be` against `HEAD` | identical |
| `cargo clippy -p pub-sign --all-targets` at `HEAD` | pass |
| `cargo clippy -p pub-sign -- -W clippy::missing_docs_in_private_items` at `HEAD` | the same 7 undocumented private items |
| `cargo test -p publet-core --test vectors` at `HEAD` | pass (6) |
| `pytest -q -k mldsa` at `HEAD` | 12 passed |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request. The re-judgement ran only the `mldsa` scenarios, because other work shares the checkout.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "269b8c476af3b4b87524575b6688d98592ca5c5e",
 "files": {
  "each:docs": {
   "README.md": "6d081c4df846f3f79f6c1ff6e75ab4e2e1bf1b1028fd3b86c9c3a1b0f7bcd06b",
   "SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "bin/pub-sign/src/main.rs": "88e519a134d7c334ae3e572d2481530020291144c90d728b5c9d09510f81c0e0"
  }
 },
 "package": "pub-sign",
 "rules": {
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "3.1": {
   "parts": {
    "testdata": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "tests": "fc0c183962e568e2331c1c3a0f45e92fccef2e222b76c15bed7fd041d2c93ebd"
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
    "tests": "fc0c183962e568e2331c1c3a0f45e92fccef2e222b76c15bed7fd041d2c93ebd"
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
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "6d081c4df846f3f79f6c1ff6e75ab4e2e1bf1b1028fd3b86c9c3a1b0f7bcd06b"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "judged_in": "0.6.2",
   "parts": {
    "manifest:dependencies": "d17fecb2487b6239e0da0757168bc39e91c3551c1c3c235f9d653aa6fd22ba45",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c1879c066f2f543d2089591506dec8925cd5af12cc7c565c4918b27028567e0f",
    "workflows": "ac6c410e0e5d7fb9c4a8ee22e25941eee58d3866f9fd4fde6fbe1964ac274acd"
   },
   "status": "carried",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "1ff29c17ecb63d24644d4547595008127ca2aded30e0d4e040cd6322b9008f86"
   },
   "status": "judged",
   "text": "6b1bfdcd02375dab61098a3388d399f682f06f85b2bf3624ef04d195660af48e"
  },
  "9.2": {
   "parts": {},
   "status": "judged",
   "text": "5fbdd5009f148a9134d00939fddadefda9851a3e1b8daf7116a527fb59efb95c"
  },
  "9.3": {
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "1ff29c17ecb63d24644d4547595008127ca2aded30e0d4e040cd6322b9008f86"
   },
   "status": "judged",
   "text": "72bf18612ced655e4fb551539145a00b9a755fe493e5dd99f4aa5a302e8875da"
  },
  "9.4": {
   "parts": {},
   "status": "judged",
   "text": "1e8f2936e7cb8f9cca9ea3b0872f39af40599ed3a42c75e29ff0ffba548001df"
  },
  "9.5": {
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "1ff29c17ecb63d24644d4547595008127ca2aded30e0d4e040cd6322b9008f86"
   },
   "status": "judged",
   "text": "01236a89e574f18234282104fbe072a26d61fd6f299a5fb817113b603d076947"
  },
  "9.7": {
   "parts": {},
   "status": "judged",
   "text": "eb462ebaa1c25054d361e00fe7127cfad8d5d45b8751c7753b7441e33cf970fe"
  },
  "9.8": {
   "judged_in": "0.6.2",
   "parts": {
    "lock:related": "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
    "readme:related": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
   },
   "status": "carried",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
