---
package: publet-store
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a6817e70c1258467919293839e8f3dbbf21c3ae6
last-release: none
---

# Quality audit: publet-store 0.6.2

Prepared by `pubrules audit prepare` at `ad53d48` plus uncommitted changes, against the Rust crate standard named above. publet-store is a library. 0.6.2 is the version to release (`pubrel next --package publet-store`), after no earlier release.

The header says "last-release: none", but crates.io has publet-store 0.6.1, released with the rest of the publet family and never audited. 0.6.2 is its first release under its own version. No diff against 0.6.1 was read: every rule was judged against the crate as it is.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 13 rules that need judgement were then judged by Claude. That meant reading the crate's `src/`, `tests/`, `TESTING.md` and `Cargo.toml`, and the repository's `README.md`, `SECURITY.md`, `Makefile`, `release.json` and `fuzz/`, and running the checks listed at the end.

What this release adds, in Sustenaut/publet#234, is key links (Section 10.5 of the specification). `Store::signatures_of` now also lists, for a key, the key-link objects whose `to` is that key, each with its author. The code does what its docs say. No test in publet-store covers the key-link branch (finding 23). publet-net's `tests/linked.rs` exercises it through a node, and `signatures_of`'s new example runs it.

The first prepare found that none of the 28 public methods of `Store` had an example. Each now has one. Writing them meant reading the code, and where that showed a doc to be imprecise, the doc was corrected (see Sections met). No finding blocks the release. The crate had no `SUPPLY-CHAIN.md` (finding 1), and the make targets did not check it (finding 2): `PUBLISHED` in the Makefile now names publet-store, and `make supply-chain` wrote the file. The first two are under Sections met. `SECURITY.md` now gives publet-store a row and links its `SUPPLY-CHAIN.md` (finding 24, now met: see §7.1). This file should be committed with the release's changes.

## Blocks a release

None. The prepare's two blocking findings, §5.4 and RS-PKG-01, are that publet-graph 0.7.0 is not on crates.io yet: see Sections met. The 28 RS-DOC-04 findings of the first prepare are fixed: see Sections met.

## Falls short of the standard

3. **§1.1 one sentence and an example** (`crates/publet-store/src/lib.rs`). the crate docs have no runnable example before their first heading.
4. **§1.2 Overview** (`crates/publet-store/src/lib.rs`). the crate docs have no Overview section.
5. **§1.4 Examples** (`crates/publet-store/src/lib.rs`). the crate docs have no Examples section.
6. **§1.5 Why this crate?** (`crates/publet-store/src/lib.rs`). the crate docs have no Why this crate? section.
7. **§1.6 Related crates** (`crates/publet-store/src/lib.rs`). the crate docs have no Related crates section.
8. **§1.7 Crate features** (`crates/publet-store/src/lib.rs`). the crate docs have no Crate features section.
9. **§1.8 Minimum Rust version** (`crates/publet-store/src/lib.rs`). the crate docs have no Minimum Rust version section.
10. **§1.9 Versioning** (`crates/publet-store/src/lib.rs`). the crate docs have no Versioning section.
11. **§1.3 a map of the page** (`crates/publet-store/src/lib.rs`). no line before Examples links to the page's sections.
12. **§5.1 Cargo.toml** (`crates/publet-store/Cargo.toml`). `documentation` is not set.
13. **§5.1 Cargo.toml** (`crates/publet-store/Cargo.toml`). `keywords` is not set.
14. **§5.1 Cargo.toml** (`crates/publet-store/Cargo.toml`). `categories` is not set.
15. **§5.1 Cargo.toml** (`crates/publet-store/Cargo.toml`). there is no explicit `include` list.
16. **§5.1 Cargo.toml** (`crates/publet-store/Cargo.toml`). `[package.metadata.docs.rs]` does not set `all-features = true`.
17. **§5.1 Cargo.toml** (`crates/publet-store/Cargo.toml`). `[package.metadata.docs.rs]` rustdoc-args lack `--generate-link-to-definition`.
18. **§5.5 The crate has no README** (`crates/publet-store/`). `cargo package --list -p publet-store` ships none, so crates.io shows no README for publet-store. The machine read the repository's `README.md`, which describes the whole of publet and is not this crate's README. The standard asks for a short README with a Documentation link, Usage, one example, Minimum Rust version and Security. RS-DOC-02 asks that its example run as a doctest. This replaces the machine's two findings on `README.md`.
19. **RS-DOC-01: there is no `_documentation` module** (`crates/publet-store/src/lib.rs`). docs.rs renders no `testing`, `supply_chain`, `security` or `changelog` page for the crate. `make doc` and `pubrules sync --check` pass because neither treats publet-store as a published library.
20. **RS-PKG-01: the package ships no licence file** (`crates/publet-store/Cargo.toml`). `license` is Apache-2.0, from the workspace, but `cargo package --list -p publet-store` lists 10 files and no `LICENSE`. publet-net ships its own (`crates/publet-net/LICENSE`).
21. **RS-VER-03: the public API is not checked against the last release** (`release.json:102-112`). publet-store's entry has no `"semver-checks": true`, which the six other libraries released with cargo-semver-checks have. So pubrel does not compare 0.6.2's API with 0.6.1's. A person decides whether to turn it on.
22. **§3.2 There are no property tests** (`crates/publet-store/Cargo.toml`: the only dev-dependency is `tempfile`). The crate states invariants that suit them. Whatever is put, removed and collected, the signature index lists exactly the `sig` objects and key links held (`store.rs:42-45`). `collect_garbage` never removes a declared member or a declared domain's manifest. `head_generation` is the highest index put. The tests check each with a few fixed inputs. The machine put this under Worth considering. It is judged to fall short, as it was for publet-graph 0.6.2, since the crate states these invariants and tests none over many inputs.
23. **§3.4 No test says what it covers** (`crates/publet-store/tests/store.rs`). None of its 22 tests has a `// covers:` comment, so `TESTING.md` names no test for any item. Read against their names, the tests exercise what they say. But no test in publet-store covers the key-link branch of `signatures_of`, which is what this release adds (`store.rs:1458`, `signed`). `a_targets_signatures_are_found_by_the_index` and `a_store_from_before_the_index_gets_it_built_when_opened` cover `sig` objects only.

## Worth considering

25. **`added_between` overflows on `from = u64::MAX`** (`crates/publet-store/src/store.rs`, `(from + 1)..=to`). Where overflow checks are on, it panics, which its docs now say under `# Panics`. Where they are off, `from + 1` wraps to 0 and the method returns what generations 0 to `to` add. Its one caller, publet-net's delta route (`crates/publet-net/src/server.rs:239-245`), rules out `from >= to` first. A `checked_add` that returns nothing would remove both. That is a code change, for a person.
26. **`StoreError::Locked`'s message names only another process** (`crates/publet-store/src/error.rs`). A second `Store::open` of the same file in one process returns it too, as `Store::open`'s example shows. The variant's doc now says so. The message, "already open in another process", is code.
27. **`head_generation` reads every domain's generation keys** (`crates/publet-store/src/store.rs`). It iterates the whole `generations` table, where a range over the domain's prefix would read only its own. publet-net calls it on every request for a domain's head (`server.rs:195`, `:396`). Its docs now state the cost. Reading a range is a code change.
28. **A store indexed before this release does not list a key link put before it.** `Store::open` builds the signature index once, and marks it built (`SIGNATURES_BUILT`). A key-link object held before the index knew key links is not indexed when the store is opened with 0.6.2. No released version wrote key links (they came in Sustenaut/publet#234), so none is expected.
29. **`SECURITY.md`'s test-vectors paragraph reads as about every published crate** (`SECURITY.md:99-103`). It says "each published crate checks itself against values from independent sources (`testdata/`)". publet-store has no test vectors, and needs none (§3.1). The paragraph could name the crates that have them.

## Judged rules

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met. Six examples hide the same helper, `manifest_for`, which builds a domain manifest whose snapshot covers the members given. Each says in a visible comment that the example of `Store::declare` builds one in full, and it does. No other example hides a line but the error plumbing.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- `crates/publet-store/src/store.rs:643`: `Store::declared`'s example hides 9 setup line(s), from `# fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dy`
- `crates/publet-store/src/store.rs:696`: `Store::declared_members`'s example hides 9 setup line(s), from `# fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dy`
- `crates/publet-store/src/store.rs:766`: `Store::members_of`'s example hides 9 setup line(s), from `# fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dy`
- `crates/publet-store/src/store.rs:1011`: `Store::undeclare`'s example hides 9 setup line(s), from `# fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dy`
- `crates/publet-store/src/store.rs:1244`: `Store::remove`'s example hides 9 setup line(s), from `# fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dy`
- `crates/publet-store/src/store.rs:1325`: `Store::collect_garbage`'s example hides 9 setup line(s), from `# fn manifest_for(members: &[String]) -> Result<(Cid, Vec<u8>), Box<dy`
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met, after this review. Every function that returns a `Result` has the section, and each was compared with the code. `put`, `put_blob`, `declare` and `remove` did not name the database failures they can return, and `tombstone` named only `StoreError`. `open` said that `Locked` means another process holds the store, but a second `Store::open` of the same file in one process returns it too. Each is fixed, and `open`'s example shows the second open refused. No error here is a promise beyond what the code does, so none is worded "fails only if".

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met, after this review. `added_between` computes `from + 1`, which overflows when `from` is `u64::MAX`. It panics where overflow checks are on, as in a debug build, or a release build that turns them on, as this workspace does (`Cargo.toml:75-76`). Its docs now have a `# Panics` section (see Worth considering, finding 25). Nothing else can panic. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, clippy passes, and no other arithmetic is done on a caller's value.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met, after this review. The methods whose cost is not plain from what they return now have a `# Complexity` section. `signatures_of` is one range read of its index. `head_generation` reads the generation keys of every domain (finding 27). `added_between` grows with `to - from`, held or not. `declared_members`, `untimestamped`, `remove`, `collect_garbage` and `scan` read the whole of a table, and say which. Nothing depends on the platform: identifiers are strings, and generation keys are zero-padded decimal.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. Generation indexes are `u64`, and `len` returns a `u64`. No public item takes or returns a `usize`.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. The crate has no `testdata/` and claims no independent source. What it stores is defined only by the publet specification. The hashing it relies on is `Cid`'s, whose vectors are in publet-core's `testdata/`.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Falls short (finding 22). There are no property tests, and the crate states invariants that suit them.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements publet's declared sets, tombstones or signature index. redb is the storage engine the crate builds on, not another implementation of the same rules.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: tempfile
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short (finding 23). No test has a `// covers:` comment, so there is no claim to check. Each test, read against its name, exercises what it says. No test in the crate covers key links.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. publet-store parses nothing of its own. `put` and the index read an object with `Object::parse` (`object_parse`). `declare` reads a manifest with `Manifest::from_object`, and `added_between` a record with `Generation::from_object` (`domain_records`). `scan` reads its keys with `Cid`'s parser (`cid_parse`). The rest is hashing with `Cid::verifies`. `put_generation`, `timestamp` and `tombstone` store what they are given without reading it.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short (finding 18). The crate has no README. The machine read the repository's, which describes the whole of publet.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met, after a change made for this release. `SECURITY.md` says how to report privately, which checks run on each pull request, nightly and at each release, and the five bugs fuzzing found. It did not name publet-store; it now gives it a supported-versions row ("the latest 0.6.x", as David chose for these rows) and links its `SUPPLY-CHAIN.md`. The package does not ship `SECURITY.md` itself, as it ships no README (finding 18).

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

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met, after this review. The machine's hits are all in the repository's `README.md`, not in this crate's documentation. The crate's own docs joined two ideas with a semicolon in three places: `put_blob` (with a "--" as well), `timestamp`, and the private `signed`. `signatures_of`'s first sentence, which Sustenaut/publet#234 wrote, carried two ideas too. Each is split. The crate root names the rule it keeps (R12) and the sections. Nothing planned is written as done.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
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
- and 3 more
<!-- /rule -->

## Sections met

- **RS-SUP-02, `SUPPLY-CHAIN.md`:** met after a change this audit made. publet-store had none, and `make supply-chain-check` missed it because `PUBLISHED` (`Makefile:94`) left publet-store out. `PUBLISHED` now names it, `make supply-chain` wrote `crates/publet-store/SUPPLY-CHAIN.md`, and `pubrules supply-chain --check publet-store` passes.
- **§6, the make targets check publet-store:** met after the same change. With publet-store in `PUBLISHED`, `make publish-check`, `make doc-coverage-check` and `make supply-chain-check` check it. `make msrv` leaves it out, as it leaves out publet-net: both ask for the workspace's toolchain (`rust-version.workspace = true`, 1.98), not publet-core's MSRV.
- **RS-PKG-01, `make publish-check`: met once publet-graph 0.7.0 is on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-store` failing. `store.rs` names `publet_graph::KEY_LINK`, which Sustenaut/publet#234 added to publet-graph, and crates.io's publet-graph 0.6.2 lacks it. This release of publet-graph is 0.7.0 (`pubrel next --package publet-graph`). Packaged together, as in `cargo publish --dry-run --locked -p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli`, all eight build, each against the packages of the others and not against the workspace. The release cuts them together. Publish publet-graph before publet-store.
- **§5.4 docs.rs build: met once publet-graph 0.7.0 is on crates.io.** Built from `cargo package --no-verify -p publet-store`, unpacked outside the repository, on nightly with docs.rs's flags, the docs fail only on `publet_graph::KEY_LINK`, resolved against crates.io's publet-graph 0.6.2: an unresolved link in `signatures_of`'s docs, and the same path in `signed` (E0433). With publet-graph, publet-domain and publet-lint patched to their packages from the joint dry run, the build passes with no warnings. It is a release-order effect, not a fault in the docs.
- **Fixed before release (were 28 findings, blocking): RS-DOC-04.** Each of the 28 public methods of `Store` has an example, as a doctest that opens a store in a temporary directory and asserts what it shows. Most show a refusal or a boundary too: a second open of a locked file, bytes that do not match their identifier, a declaration without its manifest or with the wrong members, a declared member removed without a tombstone, a record that is not a generation, a key link listed under its `to` and not its `from`. `cargo test -p publet-store --doc` runs 28, and all pass. `crates/publet-store/TESTING.md` said "0 of 27 functions have examples" and did not list `signatures_of`. Regenerated with `.venv/bin/pubrules doc-coverage publet-store` (what `make doc-coverage` now runs for it too), it says 28 of 28, and `--check` passes.
  What the findings said: `Store::open`, `put`, `signatures_of`, `put_blob`, `get_blob`, `blobs`, `get`, `contains`, `len`, `is_empty`, `cids`, `declare`, `declared`, `declared_members`, `members_of`, `put_generation`, `generation`, `head_generation`, `added_between`, `undeclare`, `timestamp`, `timestamp_of`, `untimestamped`, `tombstone`, `is_tombstoned`, `remove`, `collect_garbage` and `scan` each had no example (`crates/publet-store/src/store.rs:73` to `:677` at `ad53d48`).
- **Docs corrected with the examples.** `# Errors` of `open`, `put`, `put_blob`, `declare`, `tombstone` and `remove` (§2.3). `StoreError::Locked`'s doc. `# Panics` on `added_between` (§2.4). `# Complexity` on eight methods (§2.5). `signatures_of`'s description, which now links `KEY_LINK` and says its entries are ordered by their own identifiers, as the code orders them. `added_between` says that a generation not held, or a record that is not one, adds nothing. `head_generation`, `undeclare` and `remove` say what they return. Three sentences split (§10.1).
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** `StoreError` is `#[non_exhaustive]`, and each variant is documented.
- **§1.8 and §6, MSRV:** `cargo +1.98 check --locked -p publet-store` passes on the workspace's `rust-version`, 1.98. The crate docs do not state it (finding 9).
- **§5, include:** there is no `include` list to anchor (finding 15).
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`. It now packages publet-store too.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 31 items, 28 functions, 54 hidden setup line(s) |
| `cargo doc -p publet-store --no-deps` | pass |
| `cargo clippy -p publet-store --all-targets` | pass |
| `cargo test --doc -p publet-store` | pass (28 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | fails: `publet_graph::KEY_LINK`, against crates.io's publet-graph 0.6.2 (see Sections met) |
| `cargo publish --dry-run --locked -p publet-store` (with --allow-dirty: the tree has uncommitted changes) | fails: the same path (see Sections met) |
| `cargo +1.98 check --locked -p publet-store` (MSRV) | pass |
| `make doc-coverage-check` (the `PUBLISHED` crates, `Makefile:94`, publet-store among them) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (the `PUBLISHED` crates, publet-store among them) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement:** `cargo publish --dry-run --locked -p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli` (with --allow-dirty; before the versions are raised) | pass |
| `cargo +nightly doc --no-deps --all-features` in the packaged crate, with `--cfg docsrs -D warnings --generate-link-to-definition` and the packaged publet-graph, publet-domain and publet-lint | pass, no warnings |
| the same, against crates.io only | fails: unresolved link to `publet_graph::KEY_LINK` |
| `cargo test -p publet-store` | pass: 21 tests (1 ignored, the million-object one), 28 doctests |
| `cargo clippy -p publet-store --all-targets -- -D warnings` | pass |
| `make lint`, `make doc` | pass |
| `.venv/bin/pubrules doc-coverage --check publet-store` | fail before this review (stale); pass after regenerating `TESTING.md` |
| `.venv/bin/pubrules supply-chain --check publet-store` | pass, after `make supply-chain` wrote `SUPPLY-CHAIN.md` |
| `cargo package --list -p publet-store` | 10 files, `SUPPLY-CHAIN.md` among them; no `LICENSE`, `README.md` or `SECURITY.md` (findings 18 and 20) |
| `cargo info publet-store`, `publet-graph` (crates.io) | 0.6.1 and 0.6.2 |
| `pubrel next --package publet-graph` | 0.7.0 |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **`make msrv` for publet-store:** it is left out, as publet-net is, since it asks for the workspace's toolchain.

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
   "crates/publet-store/src/error.rs": "66d8e08cb751e25767f0821e9df8472b9821ee0472c843dad95bfd7b95b3f8dd",
   "crates/publet-store/src/lib.rs": "c82deb61ab2d711608efb9def517d9ebaad3f77f85fec918036c529e84e6ce8a",
   "crates/publet-store/src/store.rs": "297dcc2a4f876e5eb4017dd85e049a56c9917cd39ae0bbfa190a0916558adb59"
  }
 },
 "package": "publet-store",
 "rules": {
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "2.2": {
   "parts": {},
   "status": "judged",
   "text": "6a69c1bcd5be1b7803e5ff0164a573d081631495ed75beba973df0027fa51474"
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
    "tests": "80239ba5d8e9235aefc435be75cc07ba1f3338f806b2f2b702e878c22e899688"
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
    "tests": "80239ba5d8e9235aefc435be75cc07ba1f3338f806b2f2b702e878c22e899688"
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
    "crate-docs": "bce5bfc4d87970cdf7cc79feec70fcc33c09cae91cb4abee5acbb0192bb7a274",
    "readme": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "4d2a49228882aa86d7ee36391ce3b72ad81cdcc26d57049367662c19f6cb5814",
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
