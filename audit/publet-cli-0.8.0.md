---
package: publet-cli
version: 0.8.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: rust-crate-quality
commit: 269b8c476af3b4b87524575b6688d98592ca5c5e
last-release: v0.7.0
---

# Quality audit: publet-cli 0.8.0

**Moved from 0.7.0 to 0.8.0.** publet-cli 0.7.0 was released by publet#163 while these changes were judged, so they release as 0.8.0, after `v0.7.0`. What changed since `v0.7.0` is exactly the Ed25519 follow-ups this report judged again (the notes "Judged again after 3d617be"); the verdicts below were made on that diff and stand. `make publish-check` for publet-cli now fails on `publet_core::sign_legacy_ed25519`, which publet-core 0.3.1 adds and crates.io does not have yet: it passes once publet-core 0.3.1 is published, which the release order (publet-core first, the workspace pinning 0.4.0) provides. Publish publet-core 0.3.1 and publet-graph 0.6.2 (whose `after_legacy_cutoff` and `set_legacy_cutoff_passed` it calls) before publet-cli 0.8.0. This is recorded under Sections met, not as a blocker.


Prepared by `pubrules audit prepare` at `3d617be` plus uncommitted changes, against the Rust crate standard named above. publet-cli is a command-line tool (binary only): section 9 applies. 0.7.0 is the version to release (`pubrel next --package publet-cli`), after `v0.6.1`.

Every rule a machine can decide is decided below, each finding with its file and line. 14 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it; 1 more carry their verdict from 0.6.1, whose report judged them, since nothing they depend on has changed. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package publet-cli` drafts those verdicts for that review. This file should be committed with the release's changes.

Judged again after 3d617be, for the Ed25519 follow-ups (63ab820, change rows in da69b1a): the 9 rules whose scope that diff touched (§3.1, §3.2, §3.3, §3.4, §4.1, §9.2, §9.4, §9.7, §10.1) carry a note saying so. The diff answers 0.6.0 finding 13 for `pub read` and `pub bundle` in a workspace, but not for their `--dir` forms or the other commands that count signatures, and two of its docs are false. 4 findings blocked; three are fixed before release and the open part of the fourth, the parent-record check, is finding 16, for a person (see Sections met).

## Blocks a release

None. Of the four findings that blocked when this report was judged again, three are fixed and the fourth's open part is a decision for a person, moved to finding 16 below: see Sections met.

## Falls short of the standard

5. **§9.1 README** (`README.md`). the README has no why this tool section.
6. **§9.1 README** (`README.md`). the README has no related tools section.
7. **§9.1 README** (`README.md`). the README has no installation section.
8. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
9. **§4.1 fuzz targets**. carried from 0.6.1: `publet_net::wire::unpack`, `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target.
10. **§9.4 end-to-end tests**. carried from 0.6.1: no scenario runs `pub sync`, `pub witness` or `pub document`.
11. **§10.1 Writing** (`README.md`). carried from 0.6.1: README paragraphs join two ideas with a semicolon (the lines under §10.1 below). Also `warn_if_legacy`'s doc (`porcelain/src/sign.rs:1175-1176`) still says a legacy key "is refused only once attestation (Section 18.8) is in place". Attestation is in place. `sign_value`'s doc, 20 lines above, now names a different condition: the move of the release corpora to ML-DSA-87.

16. **Section 15 cutoff, for a person: the parent-record check counts a legacy signature after 2027-03-31** (`porcelain/src/corpus.rs:416`, `check_parent_signatures`). It builds its own signature graph from a parent's `objects/` and has no workspace attestation policy to hand. Applying the cutoff alone there would, after 2027-03-31, refuse every parent whose generation records only a legacy key signed, even one a trusted attester covers. Whether a parent check is a reader under Section 15, and if so passing it the workspace's trusted attesters, is a decision for a person before 2027-03-31; tracked as publet#165. Was the second half of finding 2 when judged again.

## Worth considering

13. **§3.2 property tests** (`porcelain/Cargo.toml`). proptest is not a dev-dependency.
14. **§9.2 module docs**. 321 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review.
15. **§9.4 end-to-end tests** (`tests/features/porcelain/attest.feature`). The two new scenarios read with `pub read` in a workspace. No scenario runs `pub bundle` after the cutoff; `pub read --dir` now has one.

## Needs review

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.6.1. publet-cli has no vectors of its own; the workspace's `vectors/` are checked by `make vectors-check`, which passes, and its base64 encoder keeps its RFC 4648 §10 test (`base64_is_rfc_4648s`). This release adds no encoder or format.

Judged again after 3d617be, for the Ed25519 follow-ups: still met. The diff adds two Gherkin scenarios and their steps, not vectors. Where vectors change, they are publet-core's RFC 8032 cases, now signed through `sign_legacy_ed25519`. `make vectors-check` passes again at da69b1a and leaves `testdata/` unchanged.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, unchanged from 0.6.1 (the §3.2 finding above): proptest is not a dev-dependency of publet-cli. The command-line parsing this release moved into publet-args has property tests there (no panic on any words through `Program::front`). Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged (finding 13). The new logic is `sign_value`'s branch on `SigAlg::is_legacy` and one call to `publet_graph::after_legacy_cutoff`. The date parser, the only part with many inputs, lives in publet-graph, and publet-graph's `the_legacy_cutoff_applies_only_to_a_reader_with_no_attester` tests it at the boundary (2027-03-31 and 2027-04-01) and on an unreadable date.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.1, so to judge again: `porcelain/src/main.rs`, `porcelain/src/requirement.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.1's verdict stands: Verdict: Worth considering, unchanged from 0.6.0 (finding 10 there): proptest is not a dev-dependency of publet-cli. The new `base64` is a candidate for a round-trip property against a decoder; its RFC vectors and the stand-in signer, which decodes every `target` and checks its CID, cover it for now. Finding 16 below. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as at 0.6.1: the KMS and `PUB_SIGNER` scenarios check publet's signatures and CIDs with Python's `cryptography`, `base64` and `hashlib`. This release changes only the command line, whose outside check is the Gherkin suite run through `PUBLET_BIN_DIR`.

Judged again after 3d617be, for the Ed25519 follow-ups: still met. The new scenarios compare `pub read`'s text on either side of the date. That is pub against the specification's date, and no outside implementation has one to compare against. The legacy signatures pub still makes are verified by the existing scenarios. publet-core now verifies them with `verify_strict`, as pubsign does.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: tempfile
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met (optional for a program, §9.7). No `// covers:` comments in `porcelain/`. The new scenarios in `command_line.feature` were read: `pub raed` checks exit 2 and the did-you-mean line, `pub read --help` checks help on stdout and exit 0, and the common-surface outlines run `pub` with the 26 programs. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: still met. The diff adds no `// covers:` comment in `porcelain/`. The two new scenarios were read and do what their names say. "Stops counting after 2027-03-31" reads the claim with `PUB_CREATED` at 2027-03-31 (`legacy (not yet attested)`) and at 2027-04-01 (`no: a legacy signature ...`). "An attested legacy signature counts after 2027-03-31 too" succeeds the key, attests, and reads from a checkout that trusts the new key on 2027-04-01 (`yes, by its author`). Both pass (`pytest -k attest`, 13 passed).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.1, so to judge again: `porcelain/src/main.rs`, `porcelain/src/requirement.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.1's verdict stands: Verdict: Met (optional for a binary, §9.7). There are no `// covers:` comments in `porcelain/`. The new scenarios were read and each exercises what its name says. Spot-checked: "a build signed through PUB_SIGNER" runs `pub build --sign` with a KMS-held author and checks the stored `sig` verifies; "a failing signer" makes the program exit 1 and checks nothing was stored; the two leftover-secret scenarios keep a `signing.key` beside `key-ref` and check the KMS path signs. The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: mo...
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short, carried from 0.6.1 finding 12 (`publet_net::wire::unpack`, `ProseClaim::from_object`, the `published.json` list, `Attested::read`). This release adds no reader of outside input: the new parsing is of the command line, which the person running `pub` types, through `Program::front` in publet-args, which a property test feeds arbitrary words. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: unchanged (finding 9). The diff reads one new input, `PUB_CREATED`, as the reader's date. That is the user's own environment, not outside input, and `after_legacy_cutoff` neither indexes nor panics on any string: it slices with `str::get` and treats an unreadable date as after the cutoff. Signing changes route, not parsing.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- changed since 0.6.1, so to judge again: `porcelain/src/main.rs`, `porcelain/src/requirement.rs`
- for every other file, 0.6.1's verdict stands: Verdict: Falls short, carried from 0.6.0 finding 7 (`publet_net::wire::unpack`, `ProseClaim::from_object`, the `published.json` list, `Attested::read`). This release adds one reader of outside input: the hexadecimal signature a `PUB_SIGNER` program prints (`porcelain/src/sign.rs`, `held_value`). It goes through `from_hex` and then `publet_core::attach`, which verifies the signature against the key and the object before anything is stored; `signature_verify` fuzzes the Ed25519 branch and pubsign fuzzes ML-DSA-87 `verify`. `signer_input` parses only the request pub itself made. Finding 12 below....
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Met. The README's "The `pub` command" section lists the commands, and now the common options every command takes (`-h`, `-V`, `-q`, `-v`, `-d`, `--no-input`, `--no-color`, `--describe`) and `make-public`'s `-n`/`--dry-run`, which the usage text names.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met, no longer falling short: this audit's commit fixes 0.6.1 finding 13. `SECURITY.md` now names every fuzz target (`defines_parse` included), says signature fuzzing here is Ed25519 and that pubsign fuzzes ML-DSA-87, and names both unfuzzed readers (`publet_net::wire::unpack` and `Attested::read`).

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

Verdict: Falls short, carried from 0.6.1: no "Why this tool" or "Related tools" heading, and installation and the minimum Rust version are paragraphs under "Versions and releases", not headings (the §9.1 findings above). The `--no-input`/`-n` gap 0.6.1 found (its finding 10) is fixed: the README now lists the common options and `-n`.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Guards | Status | Licence
- the usage text names 0 command(s) and 12 flag(s); the README names each
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Blocks, by blocker 4 (see the note below). At 3d617be it was met: every file in `porcelain/src/` opens with `//!` docs, and `PROGRAM` and `COMMANDS` in `main.rs` are documented. The undocumented private items are worth considering (the §9.2 finding above), as at 0.6.1. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: falls short where it was met, because one new doc is false (blocker 4). `sign_value` is documented, and `attest::apply`'s doc states the cutoff rule it now applies. But `sign_value`'s doc says `pub build` and `pub publish` sign with `warn_if_legacy`'s warning, and they print none. `warn_if_legacy`'s own doc (`porcelain/src/sign.rs:1175-1176`) gives the old refusal condition (finding 11). The diff adds no undocumented item.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.6.1, so to judge again: `porcelain/src/main.rs`, `porcelain/src/requirement.rs`
- for every other file, 0.6.1's verdict stands: Verdict: Met. Every file in `porcelain/src/` opens with `//!` docs. The new items another module relies on are documented: `SIGNER_VAR`, `held_signature`, `held_value`, `signer_input`, `base64`, `run_signer`, `can_sign`, `Session::author_key` and make_public's `Secret`. The 324 undocumented private items are worth considering (finding 17), as at 0.6.0. The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module ...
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

Verdict: Met. The versioned interface changes, and the `changed` row (`20261218T090000Z-command-line-rules.json`) records each part: an unknown command exits 2 (was 1) with the nearest command, help on stdout with exit 0, `pub --version` on one line with `pub version` keeping the detail, `--describe`, the common options, and a panic exiting 70. That is why this is 0.7.0, not a patch.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

What the machine found:
- the usage text is the same, byte for byte, as at v0.6.1
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Falls short, carried from 0.6.1 (no scenario runs `pub sync`, `pub witness`, `pub document` or `pub --help` was the gap; `pub --help` is now run). Traced by running all 750 scenarios through wrappers that log each program run: 448 scenarios run `pub`. This release's behaviour is covered end to end by `command_line.feature` (help, `--version`, `--describe`, unknown option and command over `pub` and the 26 programs), `require.feature` (exit 2 and the new unknown-command text) and `porcelain.feature`'s usage step. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: still falls short (finding 10), with one more gap worth considering (finding 15). The new scenarios run the built `pub read` on both sides of the cutoff, with and without an attester, and pass. Rotation, `pub build` and `pub publish` with a legacy key, which now sign through `sign_value`'s legacy branch, run in `attest.feature`'s Given and in `kms_keys.feature`. 150 scenarios matching attest, make_public, kms, sign, rotate, succeed, bundle, read or legacy pass. No scenario reads after the cutoff through `pub bundle` or `--dir`, and the `--dir` paths are where it does not hold (blocker 1).

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.6.1, so to judge again: `porcelain/src/main.rs`, `porcelain/src/requirement.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.1's verdict stands: Verdict: Falls short, carried from 0.6.0 finding 5: no scenario runs `pub sync`, `pub witness`, `pub document` or `pub --help`. The new behaviour is covered end to end: `kms_keys.feature` gains 6 scenarios (build signed through PUB_SIGNER, a signer over other bytes, a failing signer, no PUB_SIGNER, and two leftover local secrets) and `make_public.feature` 2 (a listed and an unlisted KMS publisher); the full functional suite, 639 scenarios, passed at #152's head. Finding 14 below. The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a f...
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met. `pub --help` lists every command with one line each, then the common options and the exit table. It changes from 0.6.1: the options and exit table are new, and `version` is listed. The `changed` row records it.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub --help` exits 0 and prints 53 lines to stdout, nothing to stderr
- the usage text is the same as at v0.6.1
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Met: optional for a program; none in `porcelain/`. See §3.4. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after 3d617be, for the Ed25519 follow-ups: still met: the diff adds none. See §3.4.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.6.1, so to judge again: `porcelain/src/main.rs`, `porcelain/src/requirement.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.1's verdict stands: Verdict: Met: optional for a binary; none in `porcelain/`. See §3.4. The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, carried from 0.6.1 (finding added above): README paragraphs that join two ideas with a semicolon, the lines the machine lists. The new README paragraph on common options is plain. Judged again for publet-core 0.3.1 after 76b79f9: `porcelain/src/sign.rs` changed only in `sign_value`'s doc, which now says `publet_core::sign` refuses Ed25519 from publet-core 0.4.0 (in 0.3.1 it still signs); no code, test or fuzz target changed. The verdict stands.

Judged again after `8311ee0`: unchanged. The new `SECURITY.md` lines are two table rows, two links and a corrected module path: plain, with no semicolons joining ideas.

Judged again after 3d617be, for the Ed25519 follow-ups: falls short as before (finding 11), and two claims are now false (blockers 3 and 4). `README.md:550` says that with no attester, `pub read` and `pub bundle` "still count" a legacy signature, with no date. `README.md:525` says a legacy workspace "warns on every signature", but `pub publish` signs without warning. `sign.rs`'s new doc repeats that claim. The `pub read` text now cites Section 15 and the date in place of "the Section 18.8 cutoff", which fixes one of 0.6.0's three wrong citations. `attest.rs:1` and `sign.rs:1176` still cite 18.8. The README's `PUB_CREATED` paragraph does not say it sets the reader's date (finding 12).

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.1, so to judge again: `README.md`, `SECURITY.md`, `porcelain/src/main.rs`, `porcelain/src/requirement.rs`
- for every other file, 0.6.1's verdict stands: Verdict: Falls short, carried from 0.6.0 finding 9: README paragraphs that join two ideas with a semicolon (for example `README.md:324`, `:355`, `:372`; the table cells at `:28-36` separate list items and are not a gap), the Section 18.8 citations for attestation that belong to Section 15, and `porcelain/src/sign.rs`'s comment that a legacy key "is refused only once attestation is in place". The new PUB_SIGNER text is in plain one-idea sentences. Finding 15 below. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just",...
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
- and 35 more
<!-- /rule -->

## Carried from 0.6.1

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.6.1)

Verdict: Nothing to judge: the README names no related tools (finding 6), as at 0.6.0.

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.1.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-core 0.3.1 and publet-graph 0.6.2 are published.** The prepare for this version found `cargo publish --dry-run -p publet-cli` failing with `error[E0432]: unresolved import publet_core::sign_legacy_ed25519`: the dry run builds against publet-core from crates.io, where 0.3.0 lacks it. The release cuts publet-core 0.3.1 first and pins it in the workspace; publish publet-core 0.3.1 to crates.io before publet-cli. The same holds for publet-graph 0.6.2: publet-cli calls `publet_graph::after_legacy_cutoff` and `Graph::set_legacy_cutoff_passed`, which only 0.6.2 has, so publish publet-graph 0.6.2 before publet-cli 0.8.0 too (its audit is `audit/publet-graph-0.6.2.md`).
- **Fixed before release (were findings 1-4, blocking, when judged again for the Ed25519 follow-ups).**
  - 1: `pub read --dir` and `pub bundle --dir` now apply the cutoff (`crate::attest::apply_cutoff`, for a read that names no attester). New scenario "A directory read alone stops counting a legacy signature after 2027-03-31" reads on 2027-03-31 and on 2027-04-01.
  - 2: `pub why` now applies the workspace's attestation policy and the cutoff (`crate::attest::apply` in `why.rs`), so evidence and its rotations (`continues_key`, through `signed_by`) count a legacy signature as `pub read` does. The parent-record check is finding 16, a decision for a person.
  - 3: the README now says `pub sign --target` and `pub make-public` warn of a legacy key and `pub build`/`pub publish` sign without a word, and that with no attester (and with `--dir`) a legacy signature counts until 2027-03-31 and not after, `pub why` alike, with `PUB_CREATED` pinning "today". That also answers finding 12.
  - 4: `sign_value`'s and `warn_if_legacy`'s docs now name which commands warn.
  - Was finding 12 (§9.3), answered by the README change in 3: (`porcelain/src/attest.rs:284-286`; `README.md:555-557`). Pinning "today" this way is acceptable: it is the reader's own environment, the same as its clock, and the scenarios need it. The test suite pins `PUB_CREATED=2026-09-16T00:00:00Z` (`tests/conftest.py:30`), so it reads before the cutoff whatever the real date. But the README says `PUB_CREATED` pins the dates of what pub makes, "for tests and reproducible runs". A job that pins it for reproducible output and also runs `pub bundle` would count legacy signatures after the cutoff without knowing it. The README should say that `PUB_CREATED` also fixes the date `pub read` and `pub bundle` judge the cutoff by.
  The `security` change row now names `pub read`, `pub bundle` (with `--dir` too) and `pub why`. What the findings said:
  1. **Section 15 cutoff: `pub read CID --dir=DIR` and `pub bundle --dir=DIR` count a legacy signature after 2027-03-31, and say it counts "until 2027-03-31"** (`porcelain/src/read.rs:158-163`, `porcelain/src/bundle.rs:59-60`). A directory names no attester, yet neither `--dir` branch calls `attest::apply` or `Graph::set_legacy_cutoff_passed`, and `Graph::default()` leaves the flag false. Run on a legacy corpus made as `attest.feature` makes one: with `PUB_CREATED=2027-04-01T12:00:00Z`, `pub read` in the workspace prints `no: a legacy signature no attestation this workspace trusts covers`, while `pub read --dir=objects` prints `legacy (not yet attested): ... which counts until 2027-03-31 (Section 15)`. `pub bundle --dir` writes `"signature": "legacy"` 19 times, where the workspace bundle writes `"unattested"`. The `security` change row says `pub read` and bundles stop counting such a signature, with no exception for `--dir`. The fix is in code, so a person decides it: in both `--dir` branches, call `graph.set_legacy_cutoff_passed(publet_graph::after_legacy_cutoff(&crate::sign::created()))`, and add a scenario for each.
  2. **Section 15 cutoff: `pub why` and the parent-record check count a legacy signature after 2027-03-31 with no attester** (`porcelain/src/why.rs:58`, `porcelain/src/corpus.rs:426`). Found by reading the code, not run end to end. `pub why` builds its graph with `load::from_objects` and never calls `attest::apply`. `publet_eval`'s `signed` (`crates/publet-eval/src/gather.rs:26`) goes through `Graph::is_signed_by`, so a legacy signature always counts toward evidence, whatever the date. `check_parent_signatures` takes its graph from `publet_domain::signature_graph`, so a parent's generation records signed by a legacy key count as `Signed` for ever. Every graph's rotation continuity (`Graph::continues_key`, which `edge_is_authoritative` uses) counts a legacy key's rotation signature on the same terms. Section 15 says a reader "MUST NOT count a legacy signature no attester it trusts has attested" after the date. Only `pub read` and `pub bundle` apply it. This fix is in code too, for a person: call `attest::apply` in `why.rs` (it has the workspace and store), and decide whether a corpus checking its parent's records is a reader under Section 15.
  3. **The README says two things the code no longer does** (`README.md:549-550`, `README.md:525-526`). Line 550 says that with `attest-trust` unset, `pub read` and `pub bundle` "still count it and show it as `legacy (not yet attested)`". From 2027-04-01 they show `unattested` and do not count it. Line 525 says a workspace still on an Ed25519 key "warns on every signature". Run: `pub publish --all` in a legacy workspace made 5 `sig` objects by the Ed25519 key and printed no warning, because `warn_if_legacy` is called only by `pub sign --target` (`porcelain/src/sign.rs:1219`) and `make public` (`porcelain/src/make_public.rs:961`). The README fix is documentation: say they count it until 2027-03-31, by the date `PUB_CREATED` pins or today's, and say which commands warn. A warning from `pub build --sign` and `pub publish` would be a code change.
  4. **`sign_value`'s doc says `pub build` and `pub publish` sign "with the warning [`warn_if_legacy`] prints"** (`porcelain/src/sign.rs:654-657`). They print none (the run in finding 3). Fix the comment to name the commands that warn, or add the call.
- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **0.6.0 finding 13 (the reader's side of the 2027-03-31 cutoff), for `pub read` and `pub bundle` in a workspace:** resolved at 63ab820. `attest::apply` sets `Graph::set_legacy_cutoff_passed` when the workspace trusts no attester. With `PUB_CREATED` at 2027-04-01, `pub read` prints `no: a legacy signature no attestation this workspace trusts covers`, and the bundle writes `unattested`. With an attester, coverage alone decides, on 2027-04-01 too. Both are run and pass in `attest.feature`. The `--dir` forms and the other readers are not resolved (blockers 1 and 2).
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p publet-cli --no-deps` | pass |
| `cargo clippy -p publet-cli --all-targets` | pass |
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items` | 321 undocumented private item(s) |
| `pub --help` | exit 0 |
| `cargo publish --dry-run --locked -p publet-cli` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| At da69b1a, for the re-judgement: `cargo build --workspace --bins` | pass |
| `cargo test -p publet-cli` | 48 passed |
| `cargo clippy -p publet-cli --all-targets` | pass |
| `cargo test -p publet-graph --test graph cutoff` | 1 passed |
| `make vectors-check` | pass, `testdata/` unchanged |
| `pytest -k attest` (functional, `PUBLET_BIN_DIR=target/debug`) | 13 passed |
| `pytest -k "attest or make_public or kms or sign or rotat or succeed or bundle or read or legacy"` | 150 passed |
| a legacy corpus by hand: `pub read` and `pub bundle`, in the workspace and with `--dir`, with `PUB_CREATED` at 2027-03-31 and 2027-04-01; `pub publish --all` with a legacy key | blockers 1 and 3 |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **At da69b1a, the full `make functional`, `make check` and a fresh `pubrules audit prepare`:** not run, because other agents share the checkout. `pub why` counting a legacy signature after the cutoff (blocker 2) was found by reading the code, not by a run.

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
   "porcelain/src/annotate.rs": "44d066ee23ca5aef5356b9796315fe602627cc763ca40f26d640f8add6b3944b",
   "porcelain/src/attest.rs": "08922572dedc4d32ce421ce85c45df01454fb42c2ad4a5fa519a483958b13ca3",
   "porcelain/src/build.rs": "5845a3066115e635bc9d240b6445723f380d74ab90526b40943b371b46902238",
   "porcelain/src/bundle.rs": "335353f3d573b79c459a050b157ec45aa664cf366aaef53a6c954317513c0ba3",
   "porcelain/src/compose.rs": "bb5b22f8cff3720ce49a1d7d35b24482c356a75dec5e623524bf367332a6f3c4",
   "porcelain/src/corpus.rs": "b4858c56bdf78d08846fc821470e1c24f762d8971b5278381057fe29b9f09900",
   "porcelain/src/document.rs": "c5ef5fdbdcd2df490b809c3cda2e5b28d8c42f7a8bf8a04a75df81f8c15f699c",
   "porcelain/src/domain.rs": "1285710e78547ac04582a7a5304d4205199518bb9ccbb01150f70eb506080abc",
   "porcelain/src/env.rs": "63dbce21cd6c2149eabb570695bd9a312e7ce11688127e2ac438a1f2bddfcfe5",
   "porcelain/src/get.rs": "b0f294b384e2e005c77b63ee0d3aabb3c020bac938dd3433b6b6bab4500c04c4",
   "porcelain/src/main.rs": "74327fcd2d7581cc5d4355585950c2e3e618c5e58d345688ac90a9b9188e9297",
   "porcelain/src/make_public.rs": "12954451d6164aeec457f75ea443e19fc1c62df1ef93055903e1bbf02cf6a981",
   "porcelain/src/payload.rs": "2344b5ae57c457a7a9ed6d2cc4bfcaf1cd33bae1b701da938817235fb046dea9",
   "porcelain/src/policy.rs": "683e6759a9c102a2dee2ac7520e0a248193fa621d83bfec8b662126584e0fb22",
   "porcelain/src/propose.rs": "aa81d33c3d8ed6171570b48d2526d619d2f9d530e04b40da2d7ed9aa0204e81f",
   "porcelain/src/read.rs": "9912de1d6298f6c20cbe39f8898e3c003aa1a42b645d9ed64035f526278ddd81",
   "porcelain/src/relate.rs": "6502948c5760018612abc264b15c82900964385299cf313ca83d8aa7dcd9c95a",
   "porcelain/src/render.rs": "67f4408374014fcb3fb55750bc497515ad79d3daa58b959f4a2fd5e978b18fae",
   "porcelain/src/requirement.rs": "b4ee588b174781a26ec1d964346669a161bc28248df800a5ee669f5810e84862",
   "porcelain/src/revise.rs": "d9d12c437fa53c9b8ca1a35d423bc990bccc891d0325098b547c8cff51d2b189",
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
    "tests": "fc0c183962e568e2331c1c3a0f45e92fccef2e222b76c15bed7fd041d2c93ebd"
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
   "judged_in": "0.7.0",
   "parts": {
    "manifest:dependencies": "a503c3e8f9338842ddb3b05721db1094919970fd744652775a84bbac8157e942",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c1879c066f2f543d2089591506dec8925cd5af12cc7c565c4918b27028567e0f",
    "workflows": "ac6c410e0e5d7fb9c4a8ee22e25941eee58d3866f9fd4fde6fbe1964ac274acd"
   },
   "status": "carried",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.7.0",
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "d99442da4ee3aaaa70f696ae5182635a06a041fd5bc61b56705e39f577c4fd25"
   },
   "status": "carried",
   "text": "6b1bfdcd02375dab61098a3388d399f682f06f85b2bf3624ef04d195660af48e"
  },
  "9.2": {
   "parts": {},
   "status": "judged",
   "text": "5fbdd5009f148a9134d00939fddadefda9851a3e1b8daf7116a527fb59efb95c"
  },
  "9.3": {
   "judged_in": "0.7.0",
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "d99442da4ee3aaaa70f696ae5182635a06a041fd5bc61b56705e39f577c4fd25"
   },
   "status": "carried",
   "text": "72bf18612ced655e4fb551539145a00b9a755fe493e5dd99f4aa5a302e8875da"
  },
  "9.4": {
   "parts": {},
   "status": "judged",
   "text": "1e8f2936e7cb8f9cca9ea3b0872f39af40599ed3a42c75e29ff0ffba548001df"
  },
  "9.5": {
   "judged_in": "0.7.0",
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "d99442da4ee3aaaa70f696ae5182635a06a041fd5bc61b56705e39f577c4fd25"
   },
   "status": "carried",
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
