---
package: publet-cli
version: 0.11.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a6817e70c1258467919293839e8f3dbbf21c3ae6
last-release: v0.10.0
---

# Quality audit: publet-cli 0.11.0

Prepared by `pubrules audit prepare` at `ad53d48`, against the Rust crate standard named above. publet-cli is a command-line tool (binary only): section 9 applies. 0.11.0 is the version to release (`pubrel next --package publet-cli`), after `v0.10.0`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 13 rules that need judgement were then judged by Claude for what changed since 0.10.0, and two verdicts are carried. This file should be committed with the release's changes.

What changed in the program is `pub key link` and `pub corpus attest`, in `porcelain/src/sign.rs` and `porcelain/src/attest.rs` (Sustenaut/publet#234). `pub key link --to=KEY --kms=REF --public-key=FILE [--from-retired=KEY]` links a key object that a KMS holds, made without `rotates`, to the workspace's key or to a retired one. It writes a `key-link` object (spec Section 10.5), which the earlier key signs at once and the KMS signs afterwards through `pub sign --prepare` and `pub sign --attach`. `pub corpus attest` commits the link with the rest of the key succession. It takes only a link both keys signed. It refuses when the key has links but none that both signed, and when finished links name different earlier keys. The one line of `main.rs` that changed is the `key` command's description in `pub --help`.

## Blocks a release

None. The finding of the prepare, RS-PKG-01, is that the publet-graph and publet-net on crates.io lack what this release adds: see Sections met.

## Falls short of the standard

1. **§9.1 README** (`README.md`). the README has no why this tool section.
2. **§9.1 README** (`README.md`). the README has no related tools section.
3. **§9.1 README** (`README.md`). the README has no installation section.
4. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
6. **§4.1 fuzz targets**. carried from 0.6.1, unchanged: `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target. The new code reads `key-link` objects from a parent corpus through `Object::parse`, which `object_parse` fuzzes, and adds no parser of its own.
7. **§9.4 end-to-end tests**. carried from 0.6.1: no scenario runs `pub witness`.
8. **§10.1 Writing** (`README.md`). carried from 0.6.1: README paragraphs join two ideas with a semicolon (the lines under §10.1 below).

## Worth considering

9. **§3.2 property tests** (`porcelain/Cargo.toml`). proptest is not a dev-dependency.
10. **§9.2 module docs**. 333 private items have no docs (`clippy::missing_docs_in_private_items`), the first under Judged rules. The five new ones are the fields of `Earlier` (`porcelain/src/sign.rs:904` to `908`).
11. **§9.4 end-to-end tests** (`tests/features/porcelain/attest.feature`). carried from 0.8.0: no scenario runs `pub bundle` after the cutoff.
12. **§9.5 usage text** (`porcelain/src/main.rs:212`). `pub key --help` names no subcommand and no flag of its own, only the common options, as since 0.6.0. `pub key link`, `--to`, `--kms`, `--public-key` and `--from-retired` are printed only in `KEY_USAGE`, after an unknown subcommand, and only inside a workspace. Listing them in `pub key --help` needs a change to the `key` command's `options`, which is code.

## Judged rules

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.10.0. `pub key link` builds its `key-link` object through publet-core's `Object::builder`, and adds no encoder or format of its own to the program, so no vector is owed here. `make vectors-check` passes (Checks run).

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, as at 0.10.0 (finding 9). What changed is command behaviour: which link `pub corpus attest` takes, and when it refuses. The scenarios in `key_link.feature` test it by running the built `pub` (§9.4), which suits it better than an invariant over random input.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Worth considering, as at 0.9.0 (finding 5). What `pub sync` lost to publet-net and publet-domain has properties there: the stream, and the replayed history. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. What the machine found: - changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature` - for every other file, 0.9.0's verdict stands: Verdict: Worth considering, unchanged (finding 5):...
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as at 0.10.0. The change implements no standard that another crate also implements. The one dev-dependency is still `tempfile`.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: tempfile
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met, as at 0.10.0 (optional for a program, §9.7). The change adds no Rust test. The 11 scenarios of `tests/features/porcelain/key_link.feature` were read, and each checks what its title says. A parent is refused before the link, and read after a link both keys signed, before and after 2027-03-31. It is refused again when either key's signature of the link is removed. A key object stating another public key is refused with nothing changed. A link from a local ML-DSA-87 key and one from a retired key both work, and a link begun and never finished is refused by `pub corpus attest`. All 11 pass against binaries built at `ad53d48` (Checks run).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Met, as at 0.9.0 (optional for a program, §9.7). The change adds no Rust test. The scenarios that run `pub sync` and those on a parent corpus check what their titles say. The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area. To judge: is the claim true? What the machine found: - changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature` - for every other file, 0.9.0's verdic...
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short, as at 0.10.0 (finding 6). `linked_from` and `stored_key` read key and `key-link` objects that may come from a parent corpus. They parse them through `Object::parse`, which `object_parse` fuzzes, and decide whether a link stands through publet-graph's `Graph::rotated_from`. Neither adds a parser. The three readers listed at 0.10.0 still have no target.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Falls short, narrower than at 0.9.0 (finding 7). `publet_net::wire::unpack`, which reads what a peer sends to `pub sync`, is now fuzzed by `wire_unpack`, and the records in it by `domain_records`. The other three readers have no target yet. The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`. To judge: is any entry point missing a target? What the machine found: - fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, sign...
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met, as at 0.10.0. `SECURITY.md` changed since 0.10.0 only for the library crates: publet-graph, publet-domain and publet-net now say "the latest 0.7.x", and publet-store has a row and a `SUPPLY-CHAIN.md` link. publet-cli's row is as it was. It says how to report privately, which check runs when, and which bugs fuzzing found. What changed in the workflows is pins (rust-ci v0.86.0, pubrel v0.11.4, integrations v0.30.0), `"semver-checks": true` in `release.json`, and a `change-notes` job that gates nothing.

Judged again after `c941d76` (Sustenaut/publet#237), which changed `.github/workflows/change-notes.yml` after the commit this report first audited: its `propose` job now installs the cargo-public-api that the pinned pubdep reads with, and may run for 30 minutes instead of 20. That job only reports the changes a pull request could record; it is `continue-on-error` and runs none of the checks `SECURITY.md` names (cargo deny, cargo vet, OSV-Scanner, fuzzing), which still run from `ci.yml` as stated. The nightly's move of `integrations.yml` to v0.30.1 is a pin. The verdict stands.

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

<!-- rule 9.1 review -->
### §9.1 Its documentation is its README and its `--help`

Verdict: Falls short, by the four README sections (findings 1 to 4) as at 0.10.0, as at 0.10.0. The README's list of commands did not name `pub key link`, and its account of sync said only rotation continues a key; this audit fixed both (`README.md:218`, `:630`), so the README and the usage text now agree. The usage text names `pub key link --to=KEY --kms=REF --public-key=FILE [--from-retired=KEY]`, and `pub --help` now describes `key` as "Register a key a KMS holds, succeed the current key, or link a KMS key to it." Both are accurate. The README's list of commands (`README.md:217`) stops at `pub key succeed`, and `README.md:629` names rotation as the only way a key continues the publisher's.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
- the usage text names 0 command(s) and 14 flag(s); the README does not name `--from-retired`
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Met for module docs, as at 0.10.0, with undocumented private items worth considering (finding 10). Their number rose from 328 to 333. The five new ones are the fields of `Earlier` (`porcelain/src/sign.rs:904` to `908`). The new functions `link`, `earlier_key`, `linked_key`, `stored_key`, `report_link` and `linked_from`, and the struct `Earlier`, each carry `///` docs that say what and why, and cite Section 10.5 where the rule comes from. `succession`'s doc now names key links. `attest.rs:345` is `write`, undocumented at 0.10.0 too, moved down by the new lines.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Met for module docs, as at 0.9.0, with undocumented private items worth considering (finding 6). Their number is still 328. `sync` in `main.rs` is shorter, and has no new item. The two new functions in `corpus.rs` are documented. The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. F...
- `porcelain/src/attest.rs:345`: missing documentation for a function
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

Verdict: Met. `pub key link`, with `--to` and `--from-retired`, is new. `pub corpus attest` now refuses a key that has key links but none both keys signed, or finished links to different earlier keys. The one `changed` row in `corpus/publets/pkg.publet-cli/unreleased` records both, and makes this a minor version. The README does not name the new subcommand yet (finding 5). The machine counts no command added because `link` is a subcommand of `key`.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

What the machine found:
- since v0.10.0: commands added none, removed none; flags added `--from-retired`, `--to`, removed none
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Falls short, as at 0.10.0 (finding 7): only `pub witness` is run by no scenario. `tests/features/porcelain/key_link.feature` runs `pub key link`, `pub sign --prepare`/`--attach` and `pub corpus attest` with a stand-in KMS, and `pub corpus status` in a child. It covers the checks `pub key link` makes and the refusals of `pub corpus attest`. `tests/features/conformance/signed_sync.feature` adds three rows, in which `pub sync` takes records from a linked key and refuses a link that only one key signed. Those 14 pass, and so do the 53 scenarios of `test_kms.py`, `test_attest.py` and `test_corpus.py`, against binaries built at `ad53d48`. Finding 11, on `pub bundle`, stands.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Falls short, narrower than at 0.9.0 (finding 8): only `pub witness` is run by no scenario. `untrusted_peer.feature` runs `pub sync` against a peer that sends the whole domain, all but one member, an object no record adds, and a record that declares another membership. `corpus.feature` runs `pub corpus upgrade` on a parent whose later generation nobody signed, and on one repaired with a signature. The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a u...
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met, with finding 12 worth considering. `pub --help` exits 0 and prints to stdout. Its one changed line, the `key` command's description, is plain and accurate. `KEY_USAGE` adds the `pub key link` form, and it is accurate. An option left out (`pub key link --to=X`) is refused with a message naming what is required. `pub key --help` lists no subcommand, as since 0.6.0.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub --help` exits 0 and prints 53 lines to stdout, nothing to stderr
- the usage text changed since v0.10.0: read the new lines
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Met, as at 0.10.0: optional for a program, and none are added in `porcelain/`.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Met, as at 0.9.0: optional for a program, and none are added in `porcelain/`. The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary. What the machine found: - changed since 0.9.0, so to judge again: `porcelain/src/corpus.rs`, `porcelain/src/main.rs`, `tests/features/command_line.feature` - for every other file, 0.9.0's verdict stands: Verdict: Met: optional for a program, and none are added in ...
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, as at 0.10.0 (finding 8): README paragraphs join two ideas with a semicolon, on the lines the machine lists. The README is unchanged since 0.10.0. The new text in `porcelain/` names things exactly (Section 10.5, `KEY_LINK`, `ROTATION_PURPOSE`). Its error messages say what is wrong and that nothing was changed. `report_link` prints the two commands the KMS's half needs. Some new doc comments and messages join two clauses with a semicolon, such as `linked_from`'s doc and the message that ends "nothing was changed". They are read by a maintainer or at a refusal, and each stays one idea.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.10.0, so to judge again: `porcelain/src/attest.rs`, `porcelain/src/main.rs`, `porcelain/src/sign.rs`
- for every other file, 0.10.0's verdict stands: Verdict: Falls short, as at 0.9.0 (finding 10): README paragraphs join two ideas with a semicolon, on the lines the machine lists. What `pub sync` prints is plain. It says what its requests carried and what the peer now knows. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done. What the machine f...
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
- and 41 more
<!-- /rule -->

## Carried from 0.10.0

<!-- rule 5.5 carried -->
### §5.5 The README is short and different from the crate docs (carried from 0.10.0)

Verdict: Falls short, as at 0.9.0, by the four README sections §9.1 lists (findings 1 to 4).

Neither the rule's words nor what it depends on (`readme`, `crate-docs`) changed since 0.10.0, whose report (`audit/publet-cli-0.10.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.10.0, as judged for 0.6.1)

Verdict: Nothing to judge: the README names no related tools (finding 6), as at 0.6.0.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.1, whose report (`audit/publet-cli-0.6.1.md`) gives the reasons.
<!-- /rule -->

## Sections met

- **§9.1, README and `--help` agree on `pub key link`:** met after a change this audit made. The README's list of commands now names `pub key link --to=KEY --kms=REF --public-key=FILE [--from-retired=KEY]`, as `KEY_USAGE` does, and its account of sync says a key continues the publisher's by rotation or by a key link.
- **RS-PKG-01, `make publish-check`: met once publet-graph 0.7.0, publet-net 0.7.0 and the workspace crates this release cuts with them are on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-cli` failing with E0425, because it builds against the publet-graph and publet-net on crates.io, which lack what this release adds, such as `publet_graph::KEY_LINK`. Packaged together, as in `cargo publish --dry-run --locked --allow-dirty -p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli`, all eight build, each against the packages of the others and not against the workspace. The release cuts them together. Publish the libraries before publet-cli.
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
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items` | 333 undocumented private item(s) |
| `pub --help` | exit 0 |
| `cargo publish --dry-run --locked -p publet-cli` | fails |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo publish --dry-run --locked --allow-dirty -p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli` (before the versions are raised) | pass |
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items`, in `sign.rs` and `attest.rs` | the five new items are `Earlier`'s fields |
| `pub key --help` | exit 0, common options only |
| `pub key bogus`, `pub key link --to=x`, in a scratch workspace | exit 1: the usage, and the options required |
| `pytest steps/test_key_link.py` (PUBLET_BIN_DIR: binaries built at `ad53d48`, with other audits' uncommitted edits to doc comments in `crates/` and no change to code) | 11 passed |
| `pytest steps/test_net.py -k link` | 3 passed |
| `pytest steps/test_kms.py steps/test_attest.py steps/test_corpus.py` | 53 passed |

## Checks not run

- **`make fuzz-smoke` and the whole of `make functional`:** CI runs them on the release pull request. The scenarios this change touches were run (Checks run).
- **The docs.rs build:** not applicable, since publet-cli has only a binary target.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "a6817e70c1258467919293839e8f3dbbf21c3ae6",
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
   "porcelain/src/annotate.rs": "b00ceb978d6285b3a8c0964cf07b34358bbb73ed670ab16168e4c96f8c56fe36",
   "porcelain/src/attest.rs": "281e36770bc2af2eb81124a16166d6202d1d8cd6d8a334d71e43e57a158b6c34",
   "porcelain/src/build.rs": "d2386f55c220bbd342d00e1bfe1940205ad5008dffcd079f7b45d7ec0fa5f6ea",
   "porcelain/src/bundle.rs": "335353f3d573b79c459a050b157ec45aa664cf366aaef53a6c954317513c0ba3",
   "porcelain/src/compose.rs": "b4068c792b8557598b742010bc7e9df81577adbead956ca357da02eee6037d7d",
   "porcelain/src/corpus.rs": "c964eef6049fbaac0d783aeae4ed439494307bae634aa251bc754c3561a3b0b2",
   "porcelain/src/document.rs": "b1969544672e221335197fe205050cf21d7053577c4970bfc8b114324a1e8398",
   "porcelain/src/domain.rs": "da79ec6c31f20fef96690911ecc126d1c78e0f47c40708e56bd9b32f98d48bbc",
   "porcelain/src/env.rs": "63dbce21cd6c2149eabb570695bd9a312e7ce11688127e2ac438a1f2bddfcfe5",
   "porcelain/src/get.rs": "b0f294b384e2e005c77b63ee0d3aabb3c020bac938dd3433b6b6bab4500c04c4",
   "porcelain/src/main.rs": "f7813615a86647bdef0bc086030ab7a266fbf57936438e41ec1ad99acdda9e34",
   "porcelain/src/make_public.rs": "12954451d6164aeec457f75ea443e19fc1c62df1ef93055903e1bbf02cf6a981",
   "porcelain/src/payload.rs": "2344b5ae57c457a7a9ed6d2cc4bfcaf1cd33bae1b701da938817235fb046dea9",
   "porcelain/src/policy.rs": "1af7fd7fa148c7b3bed7e9c45e329ca56b1b2744c660663926cdd61326e8d4a3",
   "porcelain/src/propose.rs": "aa81d33c3d8ed6171570b48d2526d619d2f9d530e04b40da2d7ed9aa0204e81f",
   "porcelain/src/read.rs": "9912de1d6298f6c20cbe39f8898e3c003aa1a42b645d9ed64035f526278ddd81",
   "porcelain/src/relate.rs": "b17610f37063688ea0cca98830db5358845b63c35ced1d1b179401c27a468bc7",
   "porcelain/src/render.rs": "67f4408374014fcb3fb55750bc497515ad79d3daa58b959f4a2fd5e978b18fae",
   "porcelain/src/requirement.rs": "b4ee588b174781a26ec1d964346669a161bc28248df800a5ee669f5810e84862",
   "porcelain/src/revise.rs": "6d11763b363a3863846c71ddc6544185bd0dfca421fc0092e143088c85b9d110",
   "porcelain/src/sign.rs": "bbbde7ba6d7fd34e785276193424754421e883ef34b4a1baaf6109d2b63b45b4",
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
    "tests": "ebc9e99fb779c7fc0d83dc97863018dba105ad4d4ffac0379dade1b7d01a0265"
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
   "judged_in": "0.10.0",
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da"
   },
   "status": "carried",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "a503c3e8f9338842ddb3b05721db1094919970fd744652775a84bbac8157e942",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "a0d7d1c27c59440100281ae094f03f5082c7bd63f157946033c0f8a8b6b51731",
    "workflows": "0ce5f05591d5f3dc69fd230eb7e5d45658b3b729d43e34372dc48d28dbb8be9a"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "dd9187f7f2f322d863ac8dde2bae450e9afc890e897b4ac734db70734ebbf38f"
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
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "dd9187f7f2f322d863ac8dde2bae450e9afc890e897b4ac734db70734ebbf38f"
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
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "dd9187f7f2f322d863ac8dde2bae450e9afc890e897b4ac734db70734ebbf38f"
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
