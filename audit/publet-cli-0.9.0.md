---
package: publet-cli
version: 0.9.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-23
auditor: pubrules audit prepare (pubrules 0.69.0)
commit: c1f4edbae2237e7b1494b2039d2a2d0cc63368d8
last-release: v0.8.0
---

# Quality audit: publet-cli 0.9.0

Prepared by `pubrules audit prepare` at `70d970a`, against the Rust crate standard named above. publet-cli is a command-line tool (binary only): section 9 applies. 0.9.0 is the version to release (`pubrel next --package publet-cli`), after `v0.8.0`.

Every rule a machine can decide is decided below, each finding with its file and line. 14 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it; 1 more carry their verdict from 0.8.0, whose report judged them, since nothing they depend on has changed. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package publet-cli` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§9.1 README** (`README.md`). the README has no why this tool section.
2. **§9.1 README** (`README.md`). the README has no related tools section.
3. **§9.1 README** (`README.md`). the README has no installation section.
4. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
7. **§4.1 fuzz targets**. carried from 0.6.1: `publet_net::wire::unpack`, `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target.
8. **§9.4 end-to-end tests**. carried from 0.6.1, narrower: no scenario runs `pub sync` or `pub witness` (`pub document` now runs, in `created.feature`).
10. **§10.1 Writing** (`README.md`). carried from 0.6.1: README paragraphs join two ideas with a semicolon (the lines under §10.1 below), README.md:366 among them, new in this release.

## Worth considering

5. **§3.2 property tests** (`porcelain/Cargo.toml`). proptest is not a dev-dependency.
6. **§9.2 module docs**. 328 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review.
9. **§9.4 end-to-end tests** (`tests/features/porcelain/attest.feature`). carried from 0.8.0: no scenario runs `pub bundle` after the cutoff.

0.8.0's finding 16 (the parent-record check counted a legacy signature after 2027-03-31) is fixed by #187: `check_parent_signatures` takes the reading workspace's `attest-trust`, or else applies the cutoff, with three scenarios in `attest.feature`.

## Needs review

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.8.0. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): none of them adds an encoder or a format, so no vector is owed. The workspace's `vectors/` are checked by `make vectors-check`, which passes at 70d970a.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, unchanged (finding 5): proptest is not a dev-dependency of publet-cli. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): what changed is command behaviour (which objects leave a corpus, when a source is refused, how a date is chosen), and each is tested by scenarios that run the built `pub` (§9.4), not by an invariant over random input.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.8.0, so to judge again: `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Worth considering, unchanged from 0.6.1 (the §3.2 finding above): proptest is not a dev-dependency of publet-cli. The command-line parsing this release moved into publet-args has property tests there (no panic on any words through `Program::front`). Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands. Judged again after 3d617be, for the Ed25519 follow-ups: unchanged (findi...
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as at 0.8.0. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): none implements a standard another crate also implements, so there is no oracle to compare with. The one dev-dependency is still `tempfile`.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: tempfile
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met (optional for a program, §9.7). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): no `// covers:` comments are added. The new tests were read: the three unit tests of `reader_trust` (#187) exercise the warning they name, and each new scenario (created.feature's two outlines over seven commands, build.feature's refusal, publish.feature's dropped branch, `--with` and key succession, attest.feature's three parent scenarios) checks what its title says.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.8.0, so to judge again: `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Met (optional for a program, §9.7). No `// covers:` comments in `porcelain/`. The new scenarios in `command_line.feature` were read: `pub raed` checks exit 2 and the did-you-mean line, `pub read --help` checks help on stdout and exit 0, and the common-surface outlines run `pub` with the 26 programs. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands. Judged again after 3d...
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short, carried (finding 7): `publet_net::wire::unpack`, `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): no new reader of outside input. `--with=CID` and pub-store's `--name` go through `Cid::from_str`, which `cid_parse` fuzzes. The parent's attestations (#187) are read by publet-graph's attestation readers, as `pub read` reads them. A source's `created` is checked by `epoch_of`, a fixed-width parse of 20 bytes.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- changed since 0.8.0, so to judge again: `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Falls short, carried from 0.6.1 finding 12 (`publet_net::wire::unpack`, `ProseClaim::from_object`, the `published.json` list, `Attested::read`). This release adds no reader of outside input: the new parsing is of the command line, which the person running `pub` types, through `Program::front` in publet-args, which a property test feeds arbitrary words. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz tar...
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short, as at 0.8.0, by the four README sections §9.1 lists (findings 1-4). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): the README changes are a sentence on `created` in the `pub build` paragraph, one on what `pub publish` exports and `--with`, and `--with` in the command list. They do not change its shape.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met, as at 0.8.0. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): `SECURITY.md` is unchanged. It says how to report privately, what deny, vet, OSV-Scanner and fuzzing check and when, and the machine traced each to `ci.yml`. No fuzzing finding is new.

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

Verdict: Falls short, as at 0.8.0 (findings 1-4: no why-this-tool, related-tools, installation or MSRV section). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): the README's command list now names `pub publish ... [--with=CID]`, as `pub`'s own command help does (`main.rs` `COMMANDS`). The README and `--help` agree.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
- the usage text names 0 command(s) and 12 flag(s); the README names each
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Met for module docs, with undocumented private items worth considering (finding 6). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): every file in `porcelain/src/` still opens with `//!` docs. The new functions (`leave`, `named_objects`, `stays_local`, `reader_trust`, `PublishArgs::parse`) carry `///` docs saying why. The new structs' fields do not, which is most of the rise from 321 to 328 undocumented private items. 0.8.0's report carried this rule as blocking (its blocker 4), and its own Blocks section lists no blocker left; nothing here blocks.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.8.0, so to judge again: `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Blocks, by blocker 4 (see the note below). At 3d617be it was met: every file in `porcelain/src/` opens with `//!` docs, and `PROGRAM` and `COMMANDS` in `main.rs` are documented. The undocumented private items are worth considering (the §9.2 finding above), as at 0.6.1. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands. Judged again after 3d617be, for the Ed25519 follow-u...
- `porcelain/src/attest.rs:259`: missing documentation for a function
- `porcelain/src/build.rs:37`: missing documentation for a constant
- `porcelain/src/build.rs:52`: missing documentation for a constant
- `porcelain/src/build.rs:261`: missing documentation for a field
- `porcelain/src/build.rs:262`: missing documentation for a field
- `porcelain/src/build.rs:263`: missing documentation for a field
- `porcelain/src/build.rs:264`: missing documentation for a field
- `porcelain/src/build.rs:265`: missing documentation for a field
- `porcelain/src/build.rs:269`: missing documentation for a method
- `porcelain/src/build.rs:274`: missing documentation for a function
<!-- /rule -->

<!-- rule 9.3 review -->
### §9.3 Its versioned interface is what users depend on

Verdict: Met. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source). The usage text is the same as at v0.8.0. What users depend on that changes is recorded: `pub build` refusing a source without `created` (#190) and the authoring commands' default date (#186) are `changed` rows, and pub-store's default naming (#189) is a `changed` row for pub-store. `pub publish --with=CID` is new, and the export that now leaves a hand-made object local is named in #188's `fixed` row with the flag. `pub publish`'s new `stays local  CID` lines are additions after its existing summary, which is unchanged.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

What the machine found:
- the usage text is the same, byte for byte, as at v0.8.0
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Falls short, carried (finding 8), but narrower: `pub document` now runs end to end (created.feature's outlines run it and `pub domain`), so the gap is `pub sync` and `pub witness`. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): each change has scenarios that run the built `pub`, listed under §3.4. The full functional suite passed at each PR's head (754 to 756 scenarios), and at 70d970a in CI. 0.8.0's finding 15 stands as worth considering (finding 9): no scenario runs `pub bundle` after the cutoff.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.8.0, so to judge again: `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Falls short, carried from 0.6.1 (no scenario runs `pub sync`, `pub witness`, `pub document` or `pub --help` was the gap; `pub --help` is now run). Traced by running all 750 scenarios through wrappers that log each program run: 448 scenarios run `pub`. This release's behaviour is covered end to end by `command_line.feature` (help, `--version`, `--describe`, unknown option and command over `pub` and the 26 programs), `require.feature` (exit 2 and the new unknown-command text) and `porcelain.feature`'s usage step. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` ...
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met, as at 0.8.0. `pub --help` exits 0 and prints to stdout, and its text is unchanged. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): `pub publish`'s line in `COMMANDS` names `--with=CID...`.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub --help` exits 0 and prints 53 lines to stdout, nothing to stderr
- the usage text is the same as at v0.8.0
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Met: optional for a program, and none are added in `porcelain/`. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source). See §3.4.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.8.0, so to judge again: `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Met: optional for a program; none in `porcelain/`. See §3.4. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands. Judged again after 3d617be, for the Ed25519 follow-ups: still met: the diff adds none. See §3.4. The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING...
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, carried (finding 10): README paragraphs that join two ideas with a semicolon, the lines listed. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): the new text is plain and names things exactly, but README.md:366 adds one more such join ("stays local and is listed; `--with=CID` publishes such an object"). 0.8.0's note on `warn_if_legacy`'s doc is resolved: that sentence is gone. The new error messages name the file, the field and a valid example (`created` is required: ... such as 2026-09-12T00:00:00Z).

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.8.0, so to judge again: `README.md`, `porcelain/src/annotate.rs`, `porcelain/src/attest.rs`, `porcelain/src/build.rs`, `porcelain/src/compose.rs`, `porcelain/src/corpus.rs`, `porcelain/src/document.rs`, `porcelain/src/domain.rs`, `porcelain/src/main.rs`, `porcelain/src/policy.rs`, `porcelain/src/relate.rs`, `porcelain/src/revise.rs`
- for every other file, 0.8.0's verdict stands: Verdict: Falls short, carried from 0.6.1 (finding added above): README paragraphs that join two ideas with a semicolon, the lines the machine lists. The new README paragraph on common options is plain. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands. Judged again after `8311ee0`: unchanged. The new `SECURITY.md` lines are two table rows, two links and a corrected module path: p...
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
- and 40 more
<!-- /rule -->

## Carried from 0.8.0

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.8.0, as judged for 0.6.1)

Verdict: Nothing to judge: the README names no related tools (finding 6), as at 0.6.0.

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.1.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.8.0.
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
| `cargo doc -p publet-cli --no-deps` | pass |
| `cargo clippy -p publet-cli --all-targets` | pass |
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items` | 328 undocumented private item(s) |
| `pub --help` | exit 0 |
| `cargo publish --dry-run --locked -p publet-cli` | pass |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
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
 "commit": "c1f4edbae2237e7b1494b2039d2a2d0cc63368d8",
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
   "porcelain/src/annotate.rs": "b00ceb978d6285b3a8c0964cf07b34358bbb73ed670ab16168e4c96f8c56fe36",
   "porcelain/src/attest.rs": "619c9f1e6bc9fa141c879dfb32b8edbf0e31a0811bb76b7845dcd7c1efca51c3",
   "porcelain/src/build.rs": "d2386f55c220bbd342d00e1bfe1940205ad5008dffcd079f7b45d7ec0fa5f6ea",
   "porcelain/src/bundle.rs": "335353f3d573b79c459a050b157ec45aa664cf366aaef53a6c954317513c0ba3",
   "porcelain/src/compose.rs": "b4068c792b8557598b742010bc7e9df81577adbead956ca357da02eee6037d7d",
   "porcelain/src/corpus.rs": "dedcf87eee7027da436d2ad2e79d182fc007d883834c380de1060dc3d18096a3",
   "porcelain/src/document.rs": "b1969544672e221335197fe205050cf21d7053577c4970bfc8b114324a1e8398",
   "porcelain/src/domain.rs": "da79ec6c31f20fef96690911ecc126d1c78e0f47c40708e56bd9b32f98d48bbc",
   "porcelain/src/env.rs": "63dbce21cd6c2149eabb570695bd9a312e7ce11688127e2ac438a1f2bddfcfe5",
   "porcelain/src/get.rs": "b0f294b384e2e005c77b63ee0d3aabb3c020bac938dd3433b6b6bab4500c04c4",
   "porcelain/src/main.rs": "bf4b94f828a185925699e260967bc053a8103fbd4ee4355615630fdba1a13ca5",
   "porcelain/src/make_public.rs": "12954451d6164aeec457f75ea443e19fc1c62df1ef93055903e1bbf02cf6a981",
   "porcelain/src/payload.rs": "2344b5ae57c457a7a9ed6d2cc4bfcaf1cd33bae1b701da938817235fb046dea9",
   "porcelain/src/policy.rs": "1af7fd7fa148c7b3bed7e9c45e329ca56b1b2744c660663926cdd61326e8d4a3",
   "porcelain/src/propose.rs": "aa81d33c3d8ed6171570b48d2526d619d2f9d530e04b40da2d7ed9aa0204e81f",
   "porcelain/src/read.rs": "9912de1d6298f6c20cbe39f8898e3c003aa1a42b645d9ed64035f526278ddd81",
   "porcelain/src/relate.rs": "b17610f37063688ea0cca98830db5358845b63c35ced1d1b179401c27a468bc7",
   "porcelain/src/render.rs": "67f4408374014fcb3fb55750bc497515ad79d3daa58b959f4a2fd5e978b18fae",
   "porcelain/src/requirement.rs": "b4ee588b174781a26ec1d964346669a161bc28248df800a5ee669f5810e84862",
   "porcelain/src/revise.rs": "6d11763b363a3863846c71ddc6544185bd0dfca421fc0092e143088c85b9d110",
   "porcelain/src/sign.rs": "dc44e06ebf61f49df7a0a2ae1dcce61d5ab62696f1e3f1ab12ebf27cbad5b1ad",
   "porcelain/src/why.rs": "2f5bbc7da3bbb2b11d9d358acfcda7dadbe4e83856b7603db0dd3630d71d23d6",
   "porcelain/src/workspace.rs": "fc1ef51e3f69ca6a5f320af33c003a38b46c222cc19d7fb7951f22bdac8deab9"
  }
 },
 "package": "publet-cli",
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
    "manifest:dev-dependencies": "db9329acead744a739ba19ec0968888659d2a7c336db867dd5d90a714dfde593"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "db9329acead744a739ba19ec0968888659d2a7c336db867dd5d90a714dfde593",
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
    "manifest:dependencies": "a503c3e8f9338842ddb3b05721db1094919970fd744652775a84bbac8157e942",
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
    "usage": "d99442da4ee3aaaa70f696ae5182635a06a041fd5bc61b56705e39f577c4fd25"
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
    "usage": "d99442da4ee3aaaa70f696ae5182635a06a041fd5bc61b56705e39f577c4fd25"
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
    "usage": "d99442da4ee3aaaa70f696ae5182635a06a041fd5bc61b56705e39f577c4fd25"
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
   "judged_in": "0.6.1",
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
