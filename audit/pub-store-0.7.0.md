---
package: pub-store
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-23
auditor: pubrules audit prepare (pubrules 0.69.0)
commit: 70d970a63c269dd4eced31f56c81015252ae8a75
last-release: pub-store-v0.6.2
---

# Quality audit: pub-store 0.7.0

Prepared by `pubrules audit prepare` at `70d970a` plus uncommitted changes, against the Rust crate standard named above. pub-store is a command-line tool (binary only): section 9 applies. 0.7.0 is the version to release (`pubrel next --package pub-store`), after `pub-store-v0.6.2`.

Every rule a machine can decide is decided below, each finding with its file and line. 14 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it; 1 more carry their verdict from 0.6.2, whose report judged them, since nothing they depend on has changed. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package pub-store` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§9.1 README** (`README.md`). the README has no why this tool section.
2. **§9.1 README** (`README.md`). the README has no related tools section.
3. **§9.1 README** (`README.md`). the README has no installation section.
4. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
7. **§10.1 Writing** (`README.md`). carried from 0.6.2: README paragraphs join two ideas with a semicolon (the lines under §10.1 below).

## Worth considering

5. **§3.2 property tests** (`bin/pub-store/Cargo.toml`). proptest is not a dev-dependency.
6. **§9.2 module docs**. 4 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review. One is new: #189 put `NAME` between `PROGRAM` and its `///` doc (`bin/pub-store/src/main.rs:20-27`), so `PROGRAM` lost its doc.

## Needs review

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.6.2. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). No vector is owed: the hashing is `Cid::of`, whose RFC 4648 identifiers are in the workspace's `vectors/`, which `make vectors-check` checks and which passes at 70d970a.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, unchanged (finding 5): the program has no property tests of its own. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). `name_of` compares `Cid::of(bytes, cid.alg())` with the parsed name, and `publet-core`'s property tests cover `Cid` round-trips.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-store/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Worth considering (the §3.2 finding above): the program has no property tests of its own. It is a thin command line over `publet-core`, `publet-store`, `publet-domain`, and `publet-core` has property tests for the logic it calls. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Not applicable, as at 0.6.2: no established tool implements this program. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). The scenarios compute the expected names independently, with Python's `hashlib` (`support/objects.py`'s `cid_of`, sha2-256 and sha2-384), and compare them with what `pub-store` prints and lists.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Nothing to judge, as at 0.6.2: the program has no Rust tests. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). Its tests are the Gherkin scenarios (§9.4). The three new ones in `store.feature` were read, and each checks what its title says.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-store/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Nothing to judge: the program has no Rust tests. Its tests are the Gherkin scenarios (§9.4). The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area. To judge: is the claim true? What the machine found: - 0 `// covers:` comments in all; spot-check that each test exercises what it claims
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met, as at 0.6.2. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). The one new input is `--name`, parsed by `Cid::from_str`, which `cid_parse` fuzzes. Object bytes still go through `publet_core` (`Object::parse` and the CBOR decoder), which `object_parse` and `cbor_decode` fuzz.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Not applicable as written, as at 0.6.2: a program has no crate docs for its README to differ from. Its documentation is the repository README and its `--help`, judged under §9.1 and §9.5. The README did not change for this release's pub-store change.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met, as at 0.6.2. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). The repository's `SECURITY.md` is unchanged. It gives private reporting, what deny, vet, OSV-Scanner and fuzzing check and when (traced to `ci.yml`), and what fuzzing has found.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `SECURITY.md:33`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:38`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:42`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:45`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:45`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:45`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:69`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:70`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:74`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:76`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:79`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.1 review -->
### §9.1 Its documentation is its README and its `--help`

Verdict: Falls short, as at 0.6.2 (findings 1-4): the repository README has no Why this tool, Related tools, Installation or Minimum Rust version heading. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). `pub-store add --help` and `pub-store generation --help` name `--name CID` and say what the default name is. The README names no `pub-store` option, so it does not disagree with `--help`.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Worth considering (finding 6). Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). The module docs say what the program does, and `name_of` has a `///` doc saying why. One slip from #189: the new `NAME` option table went in between `PROGRAM`'s `///` doc and `PROGRAM`. That doc now sits on `NAME` (main.rs:20-21), and `PROGRAM` (main.rs:27) is one of the 4 undocumented items. The fix is to move the line back, which is a change to code, so it is left for a follow-up and not made in this report.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-store/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Worth considering (the §9.2 finding above): private items without docs, listed by the machine. The module docs say what the program does. The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Do...
- `bin/pub-store/src/main.rs:14`: missing documentation for a constant
- `bin/pub-store/src/main.rs:27`: missing documentation for a constant
- `bin/pub-store/src/main.rs:363`: missing documentation for a function
- `bin/pub-store/src/main.rs:434`: missing documentation for a function
<!-- /rule -->

<!-- rule 9.3 review -->
### §9.3 Its versioned interface is what users depend on

Verdict: Met. Its versioned interface is its command line as `--describe` prints it, its stdout and its exit codes. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). Both are recorded by the `changed` row `pub-store-add-and-generation-name-by-sha2-384`: the default name changes (a caller that relied on sha2-256 now gets sha2-384), `--name` is new, and a name the bytes do not hash to exits 65 (data). The scenarios that build sha2-256 fixtures now pass their names with `--name`, as a caller with such names would.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Met. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). `store.feature` has three new scenarios, all running the built `pub-store`: unnamed it is held once under its sha2-384 name, named twice it is held once under that name, and a wrong name is refused with nothing held. Every other scenario that runs `pub-store add` or `generation` (components, net, rules, porcelain, optional, signature_status, evaluation_signatures, store) now passes `--name` and passes. The full functional suite passed at #189's head (756) and at 70d970a in CI. Sustenaut/review-tooling#50 drives `--name`, and its fallback when it is missing, from Python against a pub-store built from this change.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-store/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Traced by running all 750 scenarios through wrappers that log each program run: 100 scenarios run `pub-store`, 96 of them outside `command_line.feature` (build, components, data, evaluation_signatures, kms, net, optional, porcelain, relate, rules, signature_status, store). The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests. What the machine found: - tests/features has 3 feature files
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met. `--help` exits 0 and prints 33 lines on stdout. publet-args builds it from `PROGRAM`, which is why the machine found no usage string to compare. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). The top-level text is unchanged. `add --help` and `generation --help` list `--name CID` with what it does and the default.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub-store --help` exits 0 and prints 33 lines to stdout, nothing to stderr
- no USAGE or HELP string constant in the sources, so the usage text was not compared with the last release: read `--help`
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Nothing to judge, as at 0.6.2: no Rust tests in the program. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`).

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-store/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Nothing to judge: no Rust tests in the program. The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, carried (finding 7): README paragraphs join two ideas with a semicolon, the lines the machine lists. Judged for 0.7.0 against the diff since pub-store-v0.6.2, which is #189 (bc21991): `add` and `generation` name an object by sha2-384 (`HashAlg::DEFAULT`), and `--name=CID` stores it under a name the caller has, after checking its bytes hash to that name under the name's own algorithm (`name_of`). The program's new text is plain: `--name`'s help, `name_of`'s doc and its refusal ("the bytes on stdin do not hash to CID; nothing was stored"). That refusal joins two short clauses with a semicolon, as pub's other refusals do.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.2, so to judge again: `README.md`, `SECURITY.md`, `bin/pub-store/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short (finding added above), as at publet-cli 0.6.1: README paragraphs join two ideas with a semicolon (the lines the machine lists). The program's own text (module docs and its help in `PROGRAM`) is plain, one idea per sentence. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done. ...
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
- `README.md:366`: two ideas joined by a semicolon
- `README.md:368`: two ideas joined by a semicolon
- `README.md:385`: two ideas joined by a semicolon
- `README.md:392`: two ideas joined by a semicolon
- `README.md:429`: two ideas joined by a semicolon
- `README.md:435`: two ideas joined by a semicolon
- `README.md:447`: two ideas joined by a semicolon
- `README.md:458`: two ideas joined by a semicolon
- `README.md:575`: two ideas joined by a semicolon
- and 5 more
<!-- /rule -->

## Carried from 0.6.2

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.6.2)

Verdict: Nothing to judge: the README names no related tools (the §9.1 finding above).

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.2.
<!-- /rule -->

## Sections met

- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pub-store --no-deps` | pass |
| `cargo clippy -p pub-store --all-targets` | pass |
| `cargo clippy -p pub-store -- -W clippy::missing_docs_in_private_items` | 4 undocumented private item(s) |
| `pub-store --help` | exit 0 |
| `cargo publish --dry-run --locked -p pub-store` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p pub-store` (MSRV) | pass |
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
 "commit": "70d970a63c269dd4eced31f56c81015252ae8a75",
 "files": {
  "each:docs": {
   "README.md": "d9f981db26930e5a1eb0b45489b1f7e7980f9db3186448755cb7583bd59bf114",
   "SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "bin/pub-store/src/main.rs": "96074b8cd1f5d8635edaf2b959ac8be236bfcd395da8b800ca800fa13872fce0"
  }
 },
 "package": "pub-store",
 "rules": {
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "3.1": {
   "parts": {
    "testdata": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "tests": "ff7cc0fd872341bee77256c19a429b64883e3aaa677d77e4daa748c83cec6f7e"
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
    "tests": "ff7cc0fd872341bee77256c19a429b64883e3aaa677d77e4daa748c83cec6f7e"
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
    "readme": "d9f981db26930e5a1eb0b45489b1f7e7980f9db3186448755cb7583bd59bf114"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "3f1d41c9ef9c0ae1d87617c2ca02590afb90665d9acc5b47960ec10d5b7a9a84",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c1879c066f2f543d2089591506dec8925cd5af12cc7c565c4918b27028567e0f",
    "workflows": "727a26e639f79e523abdf5fcc5775c11412283b2b6a335bb58665ecf2897da55"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
    "usage": "cd3559edbff9a97671f49c5f0b8303fcf655a8f9d8836bfd05982dc3fcb3caac"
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
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
    "usage": "cd3559edbff9a97671f49c5f0b8303fcf655a8f9d8836bfd05982dc3fcb3caac"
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
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
    "usage": "cd3559edbff9a97671f49c5f0b8303fcf655a8f9d8836bfd05982dc3fcb3caac"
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
