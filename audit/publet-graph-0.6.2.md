---
package: publet-graph
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-19
auditor: rust-crate-quality
commit: 5326704ab2717cef73dbc57b944c918db9a054a4
last-release: none
---

# Quality audit: publet-graph 0.6.2

Prepared by `pubrules audit prepare` at `e355f60` plus uncommitted changes, against the Rust crate standard named above. publet-graph is a library. 0.6.2 is the version to release (`pubrel next --package publet-graph`). The header says "last-release: none", but crates.io has publet-graph 0.6.1, released with the rest of the publet family. The tag `publet-graph-v0.6.1` is not in this checkout, so no diff against it was read.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 13 rules that need judgement were then judged against the code at `e355f60`. That meant reading the crate's `src/`, `tests/` and `TESTING.md`, the repository's `README.md`, `SECURITY.md`, `Makefile`, `pubrules.json` and `fuzz/`, and the specification's Section 15. It also meant running the checks listed at the end against publet-graph itself.

This release adds `LEGACY_CUTOFF`, `after_legacy_cutoff` and `Graph::set_legacy_cutoff_passed`. `PathError` now implements `std::error::Error`, and the crate gains 152 doctest examples, one for every public function. Every example runs and asserts something, and every one passes. The new signature-status logic matches Section 15 (`design/spec/specification.md:3166-3173`). The test that covers it is `the_legacy_cutoff_applies_only_to_a_reader_with_no_attester`, which does what its `// covers:` comment says.

When first judged, three findings blocked: the repository's make targets did not check publet-graph, so its `TESTING.md` was stale (finding 1) and it had no `SUPPLY-CHAIN.md` (finding 2); and `after_legacy_cutoff`'s docs promised that a date that cannot be read counts as after the cutoff, which held for its shape but not for a month or day out of range (finding 3). All three are fixed (see Sections met).

Judged again after `0340bf4`. Since `b38e682`, two commits (`aab74b0`, `0340bf4`) made publet-graph a published crate. `Cargo.toml` states `rust-version` 1.88, `documentation`, `keywords`, `categories`, an anchored `include` list and docs.rs metadata. `LICENSE` and `SECURITY.md` are symlinks to the repository's. A README carries an example that runs as a doctest (`ReadmeDoctests`, `src/lib.rs:68-71`). A `_documentation` module renders `TESTING.md`, `SUPPLY-CHAIN.md` and `SECURITY.md`. The Makefile's `PUBLISHED` now names publet-graph, so `publish-check`, `msrv`, `doc-coverage-check` and `supply-chain-check` cover it, and `guard-msrv` checks it and publet-lint. No other file under `src/` or `tests/` changed (`git diff b38e682..HEAD --stat`). Every judged rule was read again for the change. Findings 13 to 21 are fixed by it (see Sections met), and finding 27 in part.

Finding 36 blocked the release when judged: the new README said docs.rs had "every public item with an example", untrue of 57 of 209 items. It is fixed in `37f650c`, with finding 37 (see Sections met). Finding 27 (§7.1) is fixed too. One finding is worth considering (38). This file should be committed with the release's changes.

## Blocks a release

Findings 1 to 3 and 36 blocked when judged and are fixed before release: see Sections met.

## Falls short of the standard

4. **§1.1 one sentence and an example** (`crates/publet-graph/src/lib.rs`). the crate docs have no runnable example before their first heading.
5. **§1.2 Overview** (`crates/publet-graph/src/lib.rs`). the crate docs have no Overview section.
6. **§1.4 Examples** (`crates/publet-graph/src/lib.rs`). the crate docs have no Examples section.
7. **§1.5 Why this crate?** (`crates/publet-graph/src/lib.rs`). the crate docs have no Why this crate? section.
8. **§1.6 Related crates** (`crates/publet-graph/src/lib.rs`). the crate docs have no Related crates section.
9. **§1.7 Crate features** (`crates/publet-graph/src/lib.rs`). the crate docs have no Crate features section.
10. **§1.8 Minimum Rust version** (`crates/publet-graph/src/lib.rs`). the crate docs have no Minimum Rust version section.
11. **§1.9 Versioning** (`crates/publet-graph/src/lib.rs`). the crate docs have no Versioning section.
12. **§1.3 a map of the page** (`crates/publet-graph/src/lib.rs`). no line before Examples links to the page's sections.
22. **§2.3 `# Errors` is imprecise in three places.**
    - `Graph::validate` (`crates/publet-graph/src/graph.rs:522`) says "Returns the first [`GraphError`] found." The code (`graph.rs:553-558`, `inadmissible`, `validate_structure`) returns `VerdictOnNonTruthApt` or `VerdictAspectNotProvenance` for a verdict annotation, `EditionDisagrees` or `ClassifiedUnderNoClass` at definitions (`edition.rs`), then `AnchorOutsideLineage` or `DisputeWithoutGrounds`. The section should name these cases.
    - `partition` (`crates/publet-graph/src/divergence.rs`, the `# Errors` above line 238) says "if a dependency closure cannot be resolved". It fails only with `GraphError::CycleClosing`, when a claim in `prose_claims` depends on itself through `depends` fields or relations (through `Graph::depends_closure`).
    - `Graph::singular_path` (`crates/publet-graph/src/singular.rs`, above line 387) says "As [`Graph::class_path`], and if a singular in the `part_of` chain is not held". It also returns `PathError::TooDeep` for a chain longer than 64 or one that returns to itself (`singular.rs:146-147`).
23. **§2.5 There are no `# Complexity` sections on the traversals.** Six traversals have none:
    - `Graph::lineage` and `Graph::depends_closure`;
    - `Graph::equivalence_class` (`graph.rs:2693`), which scans every relation for each member;
    - `Graph::undeclared_forks` (`graph.rs:1801`), which compares every pair of documents;
    - `Graph::signature_status` and `Graph::is_signed_by`, which scan every held object.

    publet-algorithms documents complexity for the `closure` and `reachable` these build on. `signature_statuses` says it makes "one pass over the graph rather than one per object", which is the kind of statement wanted. No section about platform behaviour is needed: `load::from_dir` sorts its entries.
24. **§3.2 There are no property tests** (`crates/publet-graph/Cargo.toml`: there are no dev-dependencies). The crate states invariants that suit property tests: objects "can arrive in any order" (`graph.rs:113-117`, `Graph::validate`); `depends_closure` never contains its start; equivalence classes are symmetric; `after_legacy_cutoff` handles any string (finding 3 would have been caught). This was the machine's "Worth considering" finding 24. It is judged to fall short, since the crate states these invariants and tests none of them over many inputs.
25. **§3.4 Only 4 of 76 tests say what they cover.** The four claims are true. `tests/graph.rs:1053` and `:1129` call `rotated_from`, `continues_key` and `supersedes_is_felicitous`. `:1196` asserts on all four items it names at the boundary dates. `src/singular.rs:736` tests `segment`. The other 72 tests (`tests/graph.rs`, `tests/assumption.rs`, `tests/personhood.rs`, and unit tests in `attest.rs`, `data.rs` and `quantity.rs`) carry no `// covers:`. So the regenerated `TESTING.md` lists tests against only 8 of 209 items.
26. **§4.1 Two readers of untrusted input have no fuzz target.** `attest::Attested::read` (`src/attest.rs:224`) reads an index and its chunks from a corpus. `SECURITY.md:73-74` admits it has no target. The typing of every object a corpus supplies also has none. That covers `Graph::insert` and `load::from_objects` and `load::from_dir`, through `ProseClaim`, `Relation`, `Annotation`, `Key`, `Document` and `Anchor::from_object`, and `Data`, `View`, `Solves` and `Computes::from_value`. Only `Definition::from_value` is reached by a target (`fuzz/fuzz_targets/defines_parse.rs`).
28. **§10.1 Writing.** The machine's `README.md` hits are in the repository README, not in this crate's docs. The crate's own docs also join two ideas with a semicolon in many places, for example:
    - `src/graph.rs:1744`: "Forking is permitted and cannot be prevented; what the protocol can…"
    - `src/graph.rs:1847`, `:1898` and `:2018`;
    - `src/assumption.rs:15`, `src/document.rs:654`, `src/personhood.rs:6` and `src/singular.rs:22`.

    The crate root (`src/lib.rs:4`) says the crate "implements Sections 5 through 9 of the specification". Its items also implement Sections 4.4, 10.5, 10.6, 11.6, 15 and 18.8, so the root should name the sections exactly.


## Worth considering

29. **§2.1 examples use `?`** (`crates/publet-graph/src/assumption.rs:107`). `Assumption::from_object`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
30. **§2.1 examples use `?`** (`crates/publet-graph/src/assumption.rs:198`). `Triage::from_object`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
31. **§2.1 examples use `?`** (`crates/publet-graph/src/lint.rs:52`). `check`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
32. **§2.1 examples use `?`** (`crates/publet-graph/src/lint.rs:108`). `check_in`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
33. **§2.1 examples use `?`** (`crates/publet-graph/src/personhood.rs:172`). `Attestation::from_object`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
34. **§2.1 examples use `?`** (`crates/publet-graph/src/singular.rs:451`). `Graph::singular_location`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
35. **§2.2 The hidden `key_object` and `sig_object` helpers do not say where they are shown.** In 7 examples in `src/graph.rs`, these helpers' bodies are hidden. Those examples are `rotated_from`, `continues_key`, `signature_statuses`, `signatures_of`, `is_signed_by`, `set_attested` and `set_legacy_cutoff_passed`. The `add` helper's comment points to `Graph::insert`, where its body is visible. These two say what they build but not where to see it built. The construction is visible in `Graph::signature_status` (`graph.rs:1197-1215`) and `key_of` (`graph.rs:2725-2745`), so a pointer to those would close the gap. The `set_legacy_cutoff_passed` example's `use` line names `sign_legacy_ed25519` and `verifying_key`, which appear only in hidden lines.

38. **RS-DOC-01: `_documentation` has no `changelog` page** (`crates/publet-graph/src/lib.rs:46-66`). It renders `testing`, `supply_chain` and `security`, and the standard names `changelog` too. The `include` list already names `"/CHANGELOG.md"`, but the crate has no `CHANGELOG.md` yet: for publet-core, pubrel's release commit writes it (`Release publet-core-v0.1.1` and later). `make doc` passes. Adding `pub mod changelog {}` once the file exists, after this release, closes it.

## Judged rules

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met, apart from finding 35. In every example in the crate, the only hidden lines at the example's top level are `# Ok::<…>(())` and the braces of helper bodies. `graph.rs` hides the bodies of small helpers (`add` 24 times, `build` 8, `key_object` 7, `sig_object` 7), which accounts for all 377 hidden body lines. Each helper is declared in a visible line with a comment saying what it builds, so a reader can tell where every name in the visible lines comes from, and the steps each example is about stay visible. Each hidden body repeats a construction that another example in the same file shows in full (`Graph::insert` for `add`, `Graph::signature_status` and `key_of` for keys and signatures). That is acceptable: showing those bodies 46 times would bury the line each example is about. The other files show their helpers in full, so the crate is not consistent, but neither style breaks the rule. All 152 examples were read for substance: each builds real objects or values and asserts on the function's result, and none is a placeholder.

Judged again after `0340bf4`: still met apart from finding 35. The new README example hides only `# Ok::<(), Box<dyn std::error::Error>>(())`, and its `use` lines are visible. Its use of `publet_core` without naming the crate in Usage is finding 37. The new `_documentation` module and `ReadmeDoctests` have no examples.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- `crates/publet-graph/src/graph.rs:72`: `LineageView::is_branched`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:635`: `Graph::cids`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:669`: `Graph::object`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:734`: `Graph::documents`'s example hides 12 setup line(s), from `#     let items = cites`
- `crates/publet-graph/src/graph.rs:773`: `Graph::anchor`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:809`: `Graph::anchors`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:846`: `Graph::annotations_of`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:888`: `Graph::is_retracted`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:983`: `Graph::supersedes_is_felicitous`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1036`: `Graph::rotated_from`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1110`: `Graph::continues_key`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1187`: `Graph::signature_status`'s example hides 4 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1244`: `Graph::signature_statuses`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1367`: `Graph::signatures_of`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1447`: `Graph::is_signed_by`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- and 18 more examples with hidden setup
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Falls short: finding 22. All 23 public functions that return a `Result` have an `# Errors` section, and 20 of them are exact against the code. That includes `Attested::read`, `Registry::verify`, `Graph::depends_closure` (it fails only when the closure reaches its start, as `publet_algorithms::graph::closure` does) and every `from_object` and `from_value`. The exceptions are `Graph::validate`, `partition` and `Graph::singular_path`. None is worded as a "fails only if" promise. The new `after_legacy_cutoff` returns no `Result`; its false sentence on unreadable dates is finding 3.

Judged again after `0340bf4`: unchanged. The change adds no function: `_documentation`'s submodules are empty and `ReadmeDoctests` exists only under `cfg(doctest)`. The README example's `?`s are on `ObjectBuilder::build`, `Object::parse`, `verify` and `Graph::insert`, whose `# Errors` were judged here before.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` and warns on `missing_panics_doc`, and `cargo clippy -p publet-graph --all-targets --all-features -- -D warnings` passes. A search of non-test code found no `assert!`, `unreachable!` or `todo!`. The arithmetic on wire values is safe:
- `Attested::read` compares counts as `u64`.
- `Edition`'s family sum (`quantity.rs:1156`) adds three counts already matched to list lengths.
- `undeclared_forks` divides only by a count of at least 1.

Judged again after `0340bf4`: still met. The change adds no code that runs: `include_str!` reads its files at compile time, and the build fails if one is missing. `cargo clippy -p publet-graph --all-targets --all-features -- -D warnings` passes.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Falls short: finding 23. No item has a `# Complexity` section, though the graph's traversals are the crate's main work. A `# Platform behavior` section is not needed: `load::from_dir` sorts directory entries, and nothing else depends on the platform.

Judged again after `0340bf4`: unchanged, still finding 23. No traversal's docs changed.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. `Attested::len` counts entries in an in-memory map. `Data::about`'s `usize` is a row index into the in-memory `rows`. Both index this machine's memory. Values read from the wire are kept as `u64`: `Attested::read` reads `count` and `number` with `uint` and compares them as `u64` (`attest.rs:234-263`), and `Tally` counts are `u64`. The other public `usize`s are `Attestation::entries` (counted locally when building), `Fact::row` (a row index) and the constants `MAX_ROTATIONS` and `CHUNK_ENTRIES`.

Judged again after `0340bf4`: still met. The change adds no public value with a size, index or length.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- `crates/publet-graph/src/attest.rs:356`: `Attested::len` has `usize` in its signature: does the value index this machine's memory, or come from someone else?
- `crates/publet-graph/src/data.rs:244`: `Data::about` has `usize` in its signature: does the value index this machine's memory, or come from someone else?
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. publet-graph has no `testdata/` and no `tests/vectors.rs`, and claims no independent source. What it computes (lineage, closures, signature standing under Sections 10.5 and 15) is defined only by the publet specification. No other implementation or published suite exists to draw cases from. `make vectors-check` passes for the repository's `testdata/` (publet-core and publet-algorithms).

Judged again after `0340bf4`: unchanged, still met as not applicable. No `testdata/` or test was added.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Falls short: finding 24. There are no property tests and no proptest dev-dependency. The crate states order independence and closure invariants, and the new date reader takes any string.

Judged again after `0340bf4`: unchanged, still finding 24. The dev-dependencies did not change. The README doctest is one more example, not a property test.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements the publet object graph. The one externally standardised piece the crate touches, H3 cells (`singular_location`), is parsed by publet-algorithms (`publet_algorithms::h3::Cell`), so an oracle for it belongs there.

Judged again after `0340bf4`: unchanged, still met as not applicable.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short: finding 25. All four claims were read and are true. `tests/graph.rs:1053`'s test asserts `rotated_from`, `continues_key` and `supersedes_is_felicitous` before and after both keys sign. `:1129`'s test follows a two-rotation chain with `continues_key` and refuses a forged one through `rotated_from`. `:1196`'s test asserts `after_legacy_cutoff` at 2027-03-31 and 2027-04-01, and `signature_status` with `set_legacy_cutoff_passed` true and false, with and without `set_attested`. `src/singular.rs:736` tests `segment`. But 72 of the 76 tests carry no comment.

Judged again after `0340bf4`: unchanged, still finding 25. No test changed. The four `// covers:` claims are where they were, and `make doc-coverage-check` now checks publet-graph and passes.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- `crates/publet-graph/src/singular.rs:736`: // covers: segment
- `crates/publet-graph/tests/graph.rs:1053`: // covers: Graph::rotated_from, Graph::continues_key, Graph::supersedes_is_felicitous
- `crates/publet-graph/tests/graph.rs:1129`: // covers: Graph::continues_key, Graph::rotated_from
- `crates/publet-graph/tests/graph.rs:1196`: // covers: Graph::set_legacy_cutoff_passed, Graph::set_attested, Graph::signature_status, after_legacy_cutoff
- 4 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short: finding 26. The machine looked for functions that take `&str`, `&[u8]` or a reader. publet-graph's entry points take parsed `Object`s and `Value`s instead, but their content comes from a corpus all the same. `defines_parse` reaches `Definition::from_value`. Nothing reaches `Attested::read`, or the typing that `Graph::insert` and `load` apply to every object.

Judged again after `0340bf4`: unchanged, still finding 26. The change adds no entry point. `fuzz/` did not change.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short: finding 19. publet-graph has no README, and its package ships none. The sections listed below are the repository's README, which describes all of publet.

Judged again after `0340bf4`: met, apart from findings 36 and 37. `crates/publet-graph/README.md` is short (56 lines) and different from the crate root. It has a Documentation link that says what the docs cover (finding 36 is a false word in it), Usage, one example, the minimum Rust version with its policy, and Security: report privately through the Security tab, with links to `SECURITY.md` and `SUPPLY-CHAIN.md`. Its example runs as a doctest and passes (`cargo test --doc -p publet-graph`: `ReadmeDoctests (line 96) ... ok`). Its minimum Rust version, 1.88, is `rust-version`'s, and `make msrv` builds publet-graph on it. The package ships it (`cargo package --list`). Finding 19 is fixed.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Guards | Status | Licence
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met (was falls short; finding 27 fixed in `8311ee0`). `SECURITY.md`'s supported-versions table now has a row for publet-graph (the latest 0.6.x, tags `publet-graph-vX.Y.Z`), as David decided on 2026-12-19; its supply-chain paragraph links publet-graph's `SUPPLY-CHAIN.md`; and it names `publet_graph::attest::Attested::read`, the path that exists. Before: Falls short: finding 27, and finding 2 for the `SUPPLY-CHAIN.md` that `SECURITY.md:47-51` promises. It says how to report privately (`SECURITY.md:5-8`). It says what CI checks, when, and in each release (`:27-71`), and the machine matched each check to `ci.yml`. It lists the five bugs fuzzing found (`:75-88`). But it has no supported-versions row for publet-graph, it misnames the attestation reader's path, and it does not ship in this crate.

Judged again after `1f8a505` (nightly #180 and the pubrules 0.66.2/0.67.0 moves): unchanged. Since `3a6df5e` publet's own workflow files changed only in pins: `ci.yml` calls pubrules' `rust-ci.yml` at v0.67.0 (was v0.65.1) and passes the plan's new `release` block (`records`/`versions` globs); the release workflow moved to pubrel v0.10.2 and the integrations scan to v0.27.11. The workflows `rust-ci.yml` calls moved with it: `job-tested.yml` (pubrules#399, `fa890fb`) now treats a release pull request's commit, one that changes only release records, non-code files and manifest version lines, as already tested, so the jobs publet's plan marks `untested` (gates with cargo deny and cargo vet, OSV-Scanner, and fuzz on push) take the merge base's run for that commit instead of running again. The verdict stands: such a commit has the same code and the same dependency set as its merge base, whose run did check them; every other pull request and push to `main` runs these checks as before, the merge queue still runs fuzz, and the nightly schedule runs all of them. `pubrules audit prepare` at `1f8a505` still matches each check `SECURITY.md` names to `ci.yml` on the same events.

Judged again after `0340bf4`: still falls short, finding 27. The package now ships `SECURITY.md` and renders it as `_documentation::security`. `crates/publet-graph/SUPPLY-CHAIN.md` exists and `make supply-chain-check` covers it, so finding 2's part is fixed. The supported-versions row and the misnamed `Attested::read` path remain.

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

Verdict: Falls short: finding 28. The README lines listed below belong to the repository README, which is outside this crate. The crate's own docs have the same habit of joining two ideas with a semicolon, and the crate root names its sections inexactly. The new cutoff docs (`graph.rs:122-139`, `:1570-1573`) are plain and specific, apart from the false sentence in finding 3. The crate has no "simply", "just" or marketing words.

Judged again after `0340bf4`: still falls short, finding 28, plus finding 36's false claim. The new README and `_documentation` docs are otherwise plain and specific, with no semicolons, and no "simply", "just" or marketing words. The crate root still says Sections 5 through 9 (`src/lib.rs:4`).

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
- and 22 more
<!-- /rule -->

## Sections met

- **Fixed before release (was finding 27), in `8311ee0`.** `SECURITY.md`'s supported-versions table now has a row for publet-graph (the latest 0.6.x, tags `publet-graph-vX.Y.Z`), as David decided on 2026-12-19; its supply-chain paragraph links publet-graph's `SUPPLY-CHAIN.md`; and it names `publet_graph::attest::Attested::read`, the path that exists.
  What the finding said:
  27. **§7.1 `SECURITY.md` does not cover publet-graph.** It says how to report (private advisories), what is checked and when, and what fuzzing found. But the "Supported versions" table (`SECURITY.md:18-22`) lists `publet-cli`, `publet-core` and `publet-algorithms` only, and publet-graph is now released on its own. `SECURITY.md:74` names `publet_graph::Attested::read`, a path that does not exist: it is `publet_graph::attest::Attested::read`. `SECURITY.md:47-51` says each published crate ships a `SUPPLY-CHAIN.md` and links publet-core's and publet-algorithms', not publet-graph's. A supported-versions row for publet-graph is a policy, for a person to confirm. Judged again after `0340bf4`: the package now ships `SECURITY.md` (a symlink, in `cargo package --list`), which resolves the part of this finding that pointed at finding 21. The rest stands.
- **Fixed before release (were findings 36, blocking, and 37), in `37f650c`.** The README now says docs.rs has "every public item, with an example for each public function", and its Usage names `publet-core = "0.3"`, whose types the example uses. The README doctest passes; `make -k check msrv` passes at `37f650c`. publet-lint is now in `PUBLISHED` too, so it is packaged and built on 1.88 on its own.
  What the findings said:
  36. **A false claim in the new README** (`crates/publet-graph/README.md:14-15`). It says: "[docs.rs/publet-graph](https://docs.rs/publet-graph): every public item with an example". `TESTING.md` lists 209 public items, and 57 of them have no example: the types and constants, such as `Anchor`, `Annotation` and `Assumption`. Every public *function* has one (152 of 152), which is what RS-DOC-04 asks. **Fix (documentation only):** say what is true, for example "every public item, and an example for each public function, and [`TESTING.md`](TESTING.md) for how each is tested."
  37. **§5.5 The README's Usage does not name a crate its example needs** (`crates/publet-graph/README.md:19-22`, `:29`). Usage adds only `publet-graph = "0.6"`, but the example's first line is `use publet_core::{Cid, HashAlg, Object, cbor::Value};`, and publet-graph does not re-export publet-core. A reader who copies Usage and the example gets an unresolved import. **Fix (documentation only):** add `publet-core = "0.3"` to the Usage block, the range publet-graph itself requires.
- **Fixed before release (were findings 1-3, blocking).**
  - 1 and 2: the Makefile's `PUBLISHED` names publet-graph (`Makefile:72`), and `SUPPLY_CHAIN_CRATES` is `$(PUBLISHED)`, so `make doc-coverage-check` and `make supply-chain-check` cover it, and so do `make publish-check` and `make msrv`. `crates/publet-graph/TESTING.md` is current (152 of 152 functions have examples) and `crates/publet-graph/SUPPLY-CHAIN.md` is committed. This supersedes the `DOCUMENTED` list that an earlier commit added for the same purpose, which `aab74b0` removed once publet-graph states Rust 1.88 and its dry run passes. All four targets pass at `0340bf4`.
  - 3: `after_legacy_cutoff` now also counts a month outside 01-12 or a day outside 01-31 as after the cutoff, and its doc says that only the first ten characters are read and that the day is not checked against its month. Its example asserts `2026-13-45` and `0000-00-00` count as after.
  What the findings said:
  1. **RS-TEST-03: `TESTING.md` is stale** (`crates/publet-graph/TESTING.md:5`). It says "1 of 126 functions have examples". `.venv/bin/pubrules doc-coverage --check publet-graph` exits 1 with "crates/publet-graph/TESTING.md is stale". `make doc-coverage-check` passes only because it checks the `PUBLISHED` crates (`Makefile:72`: publet-core and publet-algorithms). Yet `release.json` releases publet-graph on its own (`pkg.publet-graph`, a `cargo-package` manifest), and the package ships `TESTING.md`. **Fix:** add `publet-graph` to `PUBLISHED` in `Makefile:72`, run `make doc-coverage`, and commit `crates/publet-graph/TESTING.md`. In a scratch copy, `pubrules doc-coverage publet-graph` wrote "209 public items; 152 of 152 functions have examples", and the check then passed. Adding the crate to `PUBLISHED` also puts it under `publish-check` and `msrv`. `make msrv` runs `cargo +1.88`, taken from publet-core's `rust-version`, while publet-graph states the workspace's 1.98. A person decides how `msrv` runs for it.
  2. **RS-SUP-02: there is no `SUPPLY-CHAIN.md`** (`crates/publet-graph/`). `.venv/bin/pubrules supply-chain --check publet-graph` exits 1 ("stale; run `make supply-chain`"). `SECURITY.md:47-51` promises that every published crate ships one. **Fix:** with publet-graph in `PUBLISHED`, as for finding 1, run `make supply-chain` and commit `crates/publet-graph/SUPPLY-CHAIN.md`. In a scratch copy that wrote the file, and the check then passed. It ships once the package has the `include` list of finding 18, or with none, since Cargo's default takes every file in the crate directory.
  3. **A false claim in the new `after_legacy_cutoff` docs** (`crates/publet-graph/src/graph.rs:137-138`). The docs say: "A date that cannot be read counts as after". The code (`graph.rs:153-163`) checks only that the first ten characters look like `DDDD-DD-DD`, and then compares them as text. In a run against this crate, `2026-13-45`, `2026-99-99`, `0000-00-00` and `2027-03-31garbage` all gave `false`: none is a readable date, and each counts as before the cutoff. So the fail-closed promise ("better a legacy signature not counted than one counted for ever") does not hold for them. **Fix (documentation only):** say what the code does, for example: "Only the first ten characters are read. Unless they are four digits, a dash, two digits, a dash and two digits, `today` counts as after. The month and day are not checked, so `2026-13-45` counts as before." Checking the month and day in code instead is a person's decision.
- **Fixed after `b38e682` (were findings 13-21), by `aab74b0` and `0340bf4`.**
  - 13-18: `crates/publet-graph/Cargo.toml` sets `documentation = "https://docs.rs/publet-graph"`, five `keywords`, `categories = ["data-structures"]`, an `include` list with every pattern anchored by `/`, and `[package.metadata.docs.rs]` with `all-features = true` and `rustdoc-args = ["--generate-link-to-definition"]`.
  - 19: the crate has its own README, shipped in the package and judged under §5.5 (findings 36 and 37 are about its text).
  - 20: `crates/publet-graph/LICENSE` is a symlink to the repository's Apache-2.0 licence, and `cargo package --list -p publet-graph` lists `LICENSE`. `make publish-check` now packages the crate.
  - 21: `src/lib.rs:46-66` adds `_documentation` with `testing`, `supply_chain` and `security`, each an `include_str!` of a file the package ships. `changelog` is finding 38.
  What the findings said:
  13. **§5.1 Cargo.toml** (`crates/publet-graph/Cargo.toml`). `documentation` is not set.
  14. **§5.1 Cargo.toml** (`crates/publet-graph/Cargo.toml`). `keywords` is not set.
  15. **§5.1 Cargo.toml** (`crates/publet-graph/Cargo.toml`). `categories` is not set.
  16. **§5.1 Cargo.toml** (`crates/publet-graph/Cargo.toml`). `[package.metadata.docs.rs]` does not set `all-features = true`.
  17. **§5.1 Cargo.toml** (`crates/publet-graph/Cargo.toml`). `[package.metadata.docs.rs]` rustdoc-args lack `--generate-link-to-definition`.
  18. **§5.1 Cargo.toml** (`crates/publet-graph/Cargo.toml`). there is no explicit `include` list.
  19. **§5.5 The crate has no README** (`crates/publet-graph/`). The package ships none (`cargo package --list`), so crates.io shows no README for publet-graph. The machine read the repository's `README.md`, which describes the whole of publet and is not this crate's README. The standard asks for a short README with a Documentation link, Usage, one example, Minimum Rust version and Security. RS-DOC-02 asks that its examples run as doctests. This replaces the machine's two findings on `README.md`.
  20. **RS-PKG-01: the package ships no licence file** (`crates/publet-graph/Cargo.toml`). `license` is Apache-2.0, but `cargo package --list -p publet-graph` shows no `LICENSE`. publet-core ships its own (`crates/publet-core/LICENSE`, and `"/LICENSE"` in its `include`). `make publish-check` does not package publet-graph, for the reason given in finding 1. This is a packaging change for a person: copy the licence into the crate, and name it in the `include` list of finding 18.
  21. **RS-DOC-01: there is no `_documentation` module** (`crates/publet-graph/src/lib.rs`). The crate renders no `testing`, `supply_chain`, `security` or `changelog` pages on docs.rs. `make doc` and `pubrules sync --check` pass because neither treats publet-graph as a published library.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not. The `PathError` changed in this release is `#[non_exhaustive]`, documents each variant, and now implements `std::error::Error` (`singular.rs:68`).
- **§2.4 `# Panics`, §2.7 word size, §3.1 test vectors, §3.3 oracles:** met (see Judged rules).
- **§2.2 hidden setup:** met apart from finding 35.
- **RS-DOC-04, an example for every public function:** 152 of 152, by `make doc-coverage-check`, which now covers publet-graph. All 152 item doctests pass, and the README's.
- **§5, include:** every pattern is anchored with `/`, and `cargo package --list -p publet-graph` shows 27 files: `Cargo.toml`, `LICENSE`, `README.md`, `SECURITY.md`, `SUPPLY-CHAIN.md`, `TESTING.md`, 15 sources, 3 test files and Cargo's own files.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`, and now packages publet-graph. It passes.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings. Run again at `0340bf4` (see Checks run).
- **§1.8 and §6, MSRV:** `rust-version` falls from the workspace's 1.98 to 1.88 in a patch release, which the policy allows (it forbids only raising it in one). `make msrv` builds publet-graph on 1.88.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 209 items, 152 functions, 292 hidden setup line(s) |
| `cargo doc -p publet-graph --no-deps` | pass |
| `cargo clippy -p publet-graph --all-targets` | pass |
| `cargo test --doc -p publet-graph` | pass (152 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-graph` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p publet-graph` (MSRV) | pass |
| `make doc-coverage-check` (publet-core and publet-algorithms only, `Makefile:72`) | pass; does not check publet-graph |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (publet-core and publet-algorithms only) | pass; does not check publet-graph |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement:** `cargo test -p publet-graph --all-features` | pass: 33 + 5 + 31 + 7 tests, 152 doctests |
| `cargo clippy -p publet-graph --all-targets --all-features -- -D warnings` | pass |
| docs.rs build again, from `cargo package --no-verify -p publet-graph` unpacked outside the repository | pass, no warnings |
| `cargo package --list -p publet-graph` | 23 files; no `LICENSE`, `README.md`, `SECURITY.md` or `SUPPLY-CHAIN.md` (findings 2, 19, 20, 21) |
| `.venv/bin/pubrules doc-coverage --check publet-graph` | **fail**: `TESTING.md` stale (finding 1); passes after regenerating in a scratch copy |
| `.venv/bin/pubrules supply-chain --check publet-graph` | **fail**: no `SUPPLY-CHAIN.md` (finding 2); passes after generating in a scratch copy |
| `after_legacy_cutoff` on unreadable dates, in a scratch binary | `2026-13-45`, `2026-99-99`, `0000-00-00`, `2027-03-31garbage` give `false` (finding 3) |
| `cargo search publet-graph` | 0.6.1 on crates.io |
| **Run again at `0340bf4`:** `make guard-msrv` | pass |
| `make msrv` (`cargo +1.88 check --locked -p publet-core -p publet-algorithms -p publet-graph`) | pass |
| `make publish-check` (publet-core, publet-algorithms, publet-graph) | pass |
| `make doc-coverage-check` (now with publet-graph) | pass; `TESTING.md` current |
| `make supply-chain-check` (now with publet-graph) | pass; `SUPPLY-CHAIN.md` current |
| `make lint`, `make doc` | pass |
| `cargo test -p publet-graph --all-features` | pass: 33 + 5 + 31 + 7 tests, 153 doctests (152 items and `ReadmeDoctests`) |
| `cargo package --list -p publet-graph` | 27 files, with `LICENSE`, `README.md`, `SECURITY.md`, `SUPPLY-CHAIN.md` and `TESTING.md` |
| docs.rs build, from `cargo package --no-verify -p publet-graph` unpacked outside the repository | pass, no rustdoc warnings. The packaged `Cargo.lock` pins publet-lint 0.6.2, which is not yet on crates.io, so the build patched publet-lint, publet-core and publet-algorithms to the workspace's copies (`--config patch.crates-io...`). On docs.rs it needs publet-lint 0.6.2 published first. Nightly cargo also prints a manifest warning, `cargo::manual_readme`, on the `readme` line Cargo itself writes into the packaged manifest. |
| `cargo info publet-graph@0.6.1` | `rust-version` 1.98 |
| README claim "every public item with an example", against `TESTING.md` | false: 57 of 209 items have none (finding 36) |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **A diff against `publet-graph-v0.6.1`:** the tag is not in this checkout.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "5326704ab2717cef73dbc57b944c918db9a054a4",
 "files": {
  "each:docs": {
   "SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5",
   "crates/publet-graph/README.md": "84395669de579b8b71e33af98768bca59d15358367e9abe2c65cebad8a957e93",
   "crates/publet-graph/SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-graph/src/assumption.rs": "ecb6e04c2405fe912dbf7ef7049604f736a4035bffc1e9c5b1231fd83edd5531",
   "crates/publet-graph/src/attest.rs": "4e1b129e65290546860e615f4996a55239e180eccf9457856c6f7e131f204cec",
   "crates/publet-graph/src/data.rs": "02b502ff334cc639a71b6f1842e887140110c6e19ce970c694e4e620bf219853",
   "crates/publet-graph/src/divergence.rs": "494c6385e56090c72157b164bf811e614d0afa2c5dbef8b34d63637ff5154572",
   "crates/publet-graph/src/document.rs": "9aae3331dffc7984d76855890fb9b3962a3cb06e91ca3feb6e9d993b9dcf363b",
   "crates/publet-graph/src/edition.rs": "16615ac3156459135f33641de0d6816629935a4eb8f67fe33a0b1abdc46abbf8",
   "crates/publet-graph/src/error.rs": "87fbf7a1fb69c9297c8a781a837bd6c3402ac4027c65e2483ef85c497123a002",
   "crates/publet-graph/src/graph.rs": "861096b5f4856c0c4db797a3a7d1cd29c6db837f4923524955f32f4198137915",
   "crates/publet-graph/src/lib.rs": "d1996b6ec7f0e41b706142d8e98980d13e29d94357228c7ebd2b3612c4222e9c",
   "crates/publet-graph/src/lint.rs": "305c417cc74c5165540db6e8b65242818b8f84f38d482db856359b3d8231de7c",
   "crates/publet-graph/src/load.rs": "e3b949a2ce5df0d200d9dc7e70188143bc85cd4e73f7cc4bf47a2831fb62329e",
   "crates/publet-graph/src/personhood.rs": "7f97a7c4d5f2b156532f93ab4b44a4e03677e16b05d0dcfe2fcf20cb57632540",
   "crates/publet-graph/src/quantity.rs": "4636ec38c58d7aa07a172217b375b605793a3bda6a05347adcbb3543d178042c",
   "crates/publet-graph/src/singular.rs": "c0114275394e71219c2cc88bc01d202c76459443a9d8ca5b73c940f29fe23209",
   "crates/publet-graph/src/view.rs": "680ec4ef67e672e33574b80fec14a289a3ba44cc24084978bb911a86bac75337"
  }
 },
 "package": "publet-graph",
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
    "tests": "390d658fd843e3ad63e7aefa851bc0117e4b2af1fbf2e1059f3fd0a443bc438b"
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
    "tests": "390d658fd843e3ad63e7aefa851bc0117e4b2af1fbf2e1059f3fd0a443bc438b"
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
    "crate-docs": "6db7af704e8428eda83ddccb0355323de0fceff49bac12c59553e2e813c3d81a",
    "readme": "84395669de579b8b71e33af98768bca59d15358367e9abe2c65cebad8a957e93"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "b53f9e472c09aedcd84bd53ce61a246e01572d743fffa2cb6df01bd915098d3b",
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
