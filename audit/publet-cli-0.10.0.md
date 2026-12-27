---
package: publet-cli
version: 0.10.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-27
auditor: pubrules audit prepare (pubrules 0.75.2), judged by Claude
commit: 0e041fe92806ecae09ea7a6f8ede428515f02548
last-release: v0.9.0
---

# Quality audit: publet-cli 0.10.0

Prepared by `pubrules audit prepare` at `0e041fe` plus uncommitted changes, against the Rust crate standard named above. publet-cli is a command-line tool (binary only): section 9 applies. 0.10.0 is the version to release (`pubrel next --package publet-cli`), after `v0.9.0`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 11 rules that need judgement were then judged by Claude for what changed since 0.9.0, and four verdicts are carried.

What changed in the program is `pub sync`, in `porcelain/src/main.rs` (Sustenaut/publet#207), and what is asked of a parent corpus, in `porcelain/src/corpus.rs`. `pub sync` checks what a peer sends against the domain asked for, through `publet_net::sync`, and stores nothing unless it is the whole domain. It takes no `--from`, and refuses an option it does not know and a `--to` that is not a number, which it passed over before.

A record that the domain's manifest does not cover is refused unless the author of the manifest, or a key that continues it, signed it or a later one. `pub build` and `pub corpus upgrade` hold a parent corpus to the same rule, which is a `changed` row. The corpus that Sustenaut's projects have as a parent, publet-corpus, has three generations that nobody signed. It needs its key's signature on the newest before a project moves to this release.

## Blocks a release

None. The finding of the prepare, RS-PKG-01, is that publet-net 0.6.2 is not on crates.io yet: see Sections met.

## Falls short of the standard

1. **§9.1 README** (`README.md`). the README has no why this tool section.
2. **§9.1 README** (`README.md`). the README has no related tools section.
3. **§9.1 README** (`README.md`). the README has no installation section.
4. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
7. **§4.1 fuzz targets**. carried from 0.6.1, narrower: `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target. `publet_net::wire::unpack` has one now.
8. **§9.4 end-to-end tests**. carried from 0.6.1, narrower: no scenario runs `pub witness` (`pub sync` now runs, in `untrusted_peer.feature`).
10. **§10.1 Writing** (`README.md`). carried from 0.6.1: README paragraphs join two ideas with a semicolon (the lines under §10.1 below).

## Worth considering

5. **§3.2 property tests** (`porcelain/Cargo.toml`). proptest is not a dev-dependency.
6. **§9.2 module docs**. 328 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Judged rules.
9. **§9.4 end-to-end tests** (`tests/features/porcelain/attest.feature`). carried from 0.8.0: no scenario runs `pub bundle` after the cutoff.

## Judged rules

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.9.0. The change to `pub sync` adds no encoder and no format, so no vector is owed. `make vectors-check` passes (Checks run).

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, as at 0.9.0 (finding 5). What `pub sync` lost to publet-net and publet-domain has properties there: the stream, and the replayed history.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.9.0's verdict stands: Verdict: Worth considering, unchanged (finding 5): proptest is not a dev-dependency of publet-cli. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): what changed is command behaviour (which objects leave a corpus, when a source is refused, how a date is chosen), and each is tested by scenarios that run the built `pub` (§9.4), not by an invariant over random input. The standard, section 3. Tests, and showing how each item is tested: **...
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as at 0.9.0. The change implements no standard that another crate also implements. The one dev-dependency is still `tempfile`.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: tempfile
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met, as at 0.9.0 (optional for a program, §9.7). The change adds no Rust test. The scenarios that run `pub sync` and those on a parent corpus check what their titles say.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.9.0's verdict stands: Verdict: Met (optional for a program, §9.7). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): no `// covers:` comments are added. The new tests were read: the three unit tests of `reader_trust` (#187) exercise the warning they name, and each new scenario (created.feature's two outlines over seven commands, build.feature's refusal, publish.feature's dropped branch, `--with` and key succession, attest.feature's three parent scenarios) ...
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short, narrower than at 0.9.0 (finding 7). `publet_net::wire::unpack`, which reads what a peer sends to `pub sync`, is now fuzzed by `wire_unpack`, and the records in it by `domain_records`. The other three readers have no target yet.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short, as at 0.9.0, by the four README sections §9.1 lists (findings 1 to 4). What changed in the README is the section Serving and syncing, a paragraph on rules and their ids, and two sentences on versions. They do not change its shape.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. `SECURITY.md` says how to report privately, which check runs when, and which bugs fuzzing found. What changed since 0.9.0 is its rows for publet-domain and publet-net, and the fuzzing paragraph, which now names the generation records and the stream that a peer sends. The one reader it lists without a target is publet-graph's `Attested::read`.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `SECURITY.md:35`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:40`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:44`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:47`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:47`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:47`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:74`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Met for module docs, as at 0.9.0, with undocumented private items worth considering (finding 6). Their number is still 328. `sync` in `main.rs` is shorter, and has no new item. The two new functions in `corpus.rs` are documented.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`
- for every other file, 0.9.0's verdict stands: Verdict: Met for module docs, with undocumented private items worth considering (finding 6). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): every file in `porcelain/src/` still opens with `//!` docs. The new functions (`leave`, `named_objects`, `stays_local`, `reader_trust`, `PublishArgs::parse`) carry `///` docs saying why. The new structs' fields do not, which is most of the rise from 321 to 328 undocumented private items. 0.8.0'...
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

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Falls short, narrower than at 0.9.0 (finding 8): only `pub witness` is run by no scenario. `untrusted_peer.feature` runs `pub sync` against a peer that sends the whole domain, all but one member, an object no record adds, and a record that declares another membership. `corpus.feature` runs `pub corpus upgrade` on a parent whose later generation nobody signed, and on one repaired with a signature.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.9.0's verdict stands: Verdict: Falls short, carried (finding 8), but narrower: `pub document` now runs end to end (created.feature's outlines run it and `pub domain`), so the gap is `pub sync` and `pub witness`. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): each change has scenarios that run the built `pub`, listed under §3.4. The full functional suite passed at each PR's head (754 to 756 scenarios), and at 70d970a in CI. 0.8.0's finding 15 stands as w...
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Met, as at 0.9.0: optional for a program, and none are added in `porcelain/`.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.9.0's verdict stands: Verdict: Met: optional for a program, and none are added in `porcelain/`. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source). See §3.4. The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary. What the machine found: - changed since 0.8.0, so to ju...
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, as at 0.9.0 (finding 10): README paragraphs join two ideas with a semicolon, on the lines the machine lists. What `pub sync` prints is plain. It says what its requests carried and what the peer now knows.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.9.0, so to judge again: `README.md`, `SECURITY.md`, `porcelain/src/corpus.rs`, `porcelain/src/main.rs`
- for every other file, 0.9.0's verdict stands: Verdict: Falls short, carried (finding 10): README paragraphs that join two ideas with a semicolon, the lines listed. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): the new text is plain and names things exactly, but README.md:366 adds one more such join ("stays local and is listed; `--with=CID` publishes such an object"). 0.8.0's note on `warn_if_legacy`'s doc is resolved: that sentence is gone. The new error messages name the fil...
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
- `README.md:576`: two ideas joined by a semicolon
- and 39 more
<!-- /rule -->

## Carried from 0.9.0

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.9.0)

Verdict: Falls short, as at 0.8.0 (findings 1-4: no why-this-tool, related-tools, installation or MSRV section). Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): the README's command list now names `pub publish ... [--with=CID]`, as `pub`'s own command help does (`main.rs` `COMMANDS`). The README and `--help` agree.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
- the usage text names 0 command(s) and 12 flag(s); the README names each

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.0.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.9.0)

Verdict: Met. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source). The usage text is the same as at v0.8.0. What users depend on that changes is recorded: `pub build` refusing a source without `created` (#190) and the authoring commands' default date (#186) are `changed` rows, and pub-store's default naming (#189) is a `changed` row for pub-store. `pub publish --with=CID` is new, and the export that now leaves a hand-made object local is named in #188's `fixed` row with the flag. `pub publish`'s new `stays local  CID` lines are additions after its existing summary, which is unchanged.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

What the machine found:
- the usage text is the same, byte for byte, as at v0.8.0

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.0.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.9.0)

Verdict: Met, as at 0.8.0. `pub --help` exits 0 and prints to stdout, and its text is unchanged. Judged for 0.9.0 against the diff since v0.8.0 (#186 commands dated by `created()`, #187 parent records and attest-trust, #188 publish exports what it reaches and `--with`, #190 build refuses an undated source): `pub publish`'s line in `COMMANDS` names `--with=CID...`.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub --help` exits 0 and prints 53 lines to stdout, nothing to stderr
- the usage text is the same as at v0.8.0

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.9.0.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.9.0, as judged for 0.6.1)

Verdict: Nothing to judge: the README names no related tools (finding 6), as at 0.6.0.

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.1.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.8.0.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.9.0.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-domain and publet-net 0.6.2 are on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-cli` failing, because crates.io has publet-domain and publet-net only up to 0.6.1 and the workspace asks for 0.6.2. Packaged together, as in `cargo publish --dry-run --locked -p publet-domain -p publet-net -p pub-serve -p pub-sync -p publet-cli`, all five build, each against the packages of the others and not against the workspace. The release cuts them together. Publish them in that order.
- **§9.3, what changed since the carried verdict:** `pub sync` takes no `--from` and refuses what it does not know, which is a `changed` row. The usage text never named `--from`, so the verdict was carried.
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
| `cargo publish --dry-run --locked -p publet-cli` (with --allow-dirty: the tree has uncommitted changes) | fails |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo publish --dry-run --locked -p publet-domain -p publet-net -p pub-serve -p pub-sync -p publet-cli` (with --allow-dirty; before the versions of the programs are raised) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "0e041fe92806ecae09ea7a6f8ede428515f02548",
 "files": {
  "each:docs": {
   "README.md": "0e52ba47b52eceac7eb3d1ece9d0da73c82a565412dc22dea3c5ce32c543b3ba",
   "SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "porcelain/src/annotate.rs": "b00ceb978d6285b3a8c0964cf07b34358bbb73ed670ab16168e4c96f8c56fe36",
   "porcelain/src/attest.rs": "619c9f1e6bc9fa141c879dfb32b8edbf0e31a0811bb76b7845dcd7c1efca51c3",
   "porcelain/src/build.rs": "d2386f55c220bbd342d00e1bfe1940205ad5008dffcd079f7b45d7ec0fa5f6ea",
   "porcelain/src/bundle.rs": "335353f3d573b79c459a050b157ec45aa664cf366aaef53a6c954317513c0ba3",
   "porcelain/src/compose.rs": "b4068c792b8557598b742010bc7e9df81577adbead956ca357da02eee6037d7d",
   "porcelain/src/corpus.rs": "c964eef6049fbaac0d783aeae4ed439494307bae634aa251bc754c3561a3b0b2",
   "porcelain/src/document.rs": "b1969544672e221335197fe205050cf21d7053577c4970bfc8b114324a1e8398",
   "porcelain/src/domain.rs": "da79ec6c31f20fef96690911ecc126d1c78e0f47c40708e56bd9b32f98d48bbc",
   "porcelain/src/env.rs": "63dbce21cd6c2149eabb570695bd9a312e7ce11688127e2ac438a1f2bddfcfe5",
   "porcelain/src/get.rs": "b0f294b384e2e005c77b63ee0d3aabb3c020bac938dd3433b6b6bab4500c04c4",
   "porcelain/src/main.rs": "b721c95b5a663f5e380e2ed0b495d4faf68e8f6c5ce710f343d93d4edf070b08",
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
    "tests": "1fe4fae3e994010260bd2abdfe39d1aefc16e93f32b2f3308b2d9b6f52802287"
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
    "tests": "1fe4fae3e994010260bd2abdfe39d1aefc16e93f32b2f3308b2d9b6f52802287"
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
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "0e52ba47b52eceac7eb3d1ece9d0da73c82a565412dc22dea3c5ce32c543b3ba"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "a503c3e8f9338842ddb3b05721db1094919970fd744652775a84bbac8157e942",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c075d476f6099ac5db45f467aef73c3c8adf2e6a67b755b57ec72ef1fb0cbb05",
    "workflows": "8457369b18ddb645313fcae4864a8e47cc7a0babe5c8e0b1285a649c4fd5158b"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.9.0",
   "parts": {
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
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
   "judged_in": "0.9.0",
   "parts": {
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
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
   "judged_in": "0.9.0",
   "parts": {
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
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
