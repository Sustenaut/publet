---
package: publet-graph
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: rust-crate-quality
commit: ad53d486cae9e209a7acfe590ed227f34d827c5c
last-release: publet-graph-v0.6.2
---

# Quality audit: publet-graph 0.7.0

Prepared by `pubrules audit prepare` at `ad53d48` plus uncommitted changes, against the Rust crate standard named above. publet-graph is a library. 0.7.0 is the version to release (`pubrel next --package publet-graph`), after `publet-graph-v0.6.2`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 12 rules that need judgement were then judged against `ad53d48` plus the doc-comment changes described below. That meant reading `git diff publet-graph-v0.6.2..HEAD -- crates/publet-graph`, the repository files the rules' scopes name that changed since the tag (`SECURITY.md`, `ci.yml`, `fuzz/`, `tests/features/command_line.feature`), the specification's Section 10.5 (`design/spec/specification.md:2334-2356`), and the crate's unreleased change records. One rule, §5.5, carries its verdict from 0.6.2, whose report judged it. For every file the diff does not touch, 0.6.2's verdicts stand.

What 0.7.0 changes, all in `src/graph.rs` and `src/lib.rs` (publet#233, publet#234):

- **Added:** `KEY_LINK`, the `key-link` kind, re-exported from `lib.rs`.
- **Changed:** `Graph::rotated_from` reads a key link for a key object made without `rotates`. A link counts when the successor authored it, it names the successor in `to`, and both keys signed it for `ROTATION_PURPOSE`. Two counted links naming different earlier keys count for nothing. A key object with `rotates` reads no link. `continues_key`, `supersedes_is_felicitous` and everything else that follows rotations follow links too.
- **Internal:** `SUPPLY-CHAIN.md` names newer `proc-macro2`, `syn` and `thiserror` versions. `TESTING.md` lists the two new tests.

The code matches Section 10.5 (`specification.md:2341-2356`), read line by line. The private `linked_from` (`graph.rs:1136-1170`) skips any link whose author or `to` is not the successor, whose `from` is not an identifier, or whose `from` is the successor itself. It also skips a link that either key has not signed for `rotation`. Only then does it compare a link's `from` with the links already counted, so a link that one key has not signed cannot cancel a counted one. `rotated_from` calls it only when the key object has no `rotates` field (`graph.rs:1122-1124`). The two new tests do what their `// covers:` comments say (§3.4). The release is 0.7.0 because `rotated_from` now answers `Some` where 0.6.2 answered `None`, and the change is recorded as `changed`.

**Doc changes made in this audit** (doc comments only, `src/graph.rs`). As written, `rotated_from` said "Two links that name different earlier keys for one successor leave it rotating from neither", and `KEY_LINK`'s docs did not mention that rule. Read literally, any two links cancel each other, even one that nobody signed. An unsigned link costs nothing to write, so the distinction matters. The docs now say that a link either key has not signed counts for nothing, and that only two counted links cancel. `KEY_LINK`'s docs now say when a link counts, that `rotated_from` reads links only for a key object without `rotates`, and that two counted links to different keys leave the key continuing neither. `rotated_from` also says that a key object with `rotates` reads no link even when its rotation is unsigned, which `graph.rs:1122-1128` does. The private `linked_from`'s docs lost a semicolon. `pubrules audit prepare --package publet-graph --force` was then run again. The doctests, `make lint`, `make doc` and `make doc-coverage-check` pass afterwards (see Checks run).

One finding blocks the release (1): the README's Usage line names 0.6, so a reader who copies it does not get 0.7.0. It needs a one-line README edit, which this audit was not asked to make. Sixteen findings fall short (2 to 17), one of them new for 0.7.0 (16, `SECURITY.md`'s row for publet-graph). Ten are worth considering (18 to 27). This file should be committed with the release's changes.

## Blocks a release

None. The one finding this audit first counted here, §5.5's README Usage line that still named `publet-graph = "0.6"`, was fixed before release: the line now says `"0.7"` (`crates/publet-graph/README.md:22`).

## Falls short of the standard

2. **§1.1 one sentence and an example** (`crates/publet-graph/src/lib.rs`). the crate docs have no runnable example before their first heading.
3. **§1.2 Overview** (`crates/publet-graph/src/lib.rs`). the crate docs have no Overview section.
4. **§1.4 Examples** (`crates/publet-graph/src/lib.rs`). the crate docs have no Examples section.
5. **§1.5 Why this crate?** (`crates/publet-graph/src/lib.rs`). the crate docs have no Why this crate? section.
6. **§1.6 Related crates** (`crates/publet-graph/src/lib.rs`). the crate docs have no Related crates section.
7. **§1.7 Crate features** (`crates/publet-graph/src/lib.rs`). the crate docs have no Crate features section.
8. **§1.8 Minimum Rust version** (`crates/publet-graph/src/lib.rs`). the crate docs have no Minimum Rust version section.
9. **§1.9 Versioning** (`crates/publet-graph/src/lib.rs`). the crate docs have no Versioning section.
10. **§1.3 a map of the page** (`crates/publet-graph/src/lib.rs`). no line before Examples links to the page's sections.
11. **§2.3 `# Errors` is imprecise in three places.** This is 0.6.2's finding 22, unchanged.
    - `Graph::validate` (`crates/publet-graph/src/graph.rs:544`) says "Returns the first [`GraphError`] found." The code returns `VerdictOnNonTruthApt` or `VerdictAspectNotProvenance` for a verdict annotation, then `EditionDisagrees` or `ClassifiedUnderNoClass` at definitions (`edition.rs`), then `AnchorOutsideLineage` or `DisputeWithoutGrounds`. The section should name these cases.
    - `partition` (`crates/publet-graph/src/divergence.rs`, the `# Errors` above line 238) says "if a dependency closure cannot be resolved". It fails only with `GraphError::CycleClosing`, when a claim in `prose_claims` depends on itself.
    - `Graph::singular_path` (`crates/publet-graph/src/singular.rs`, above line 387) does not name `PathError::TooDeep`, for a chain longer than 64 or one that returns to itself.
12. **§2.5 There are no `# Complexity` sections on the traversals.** This is 0.6.2's finding 23. It now applies to one more function. `Graph::rotated_from` (`graph.rs:1117`) now scans every held object for key links when a key object has no `rotates`. For each link the successor authored, `signed_by` scans every held object twice more. `continues_key` (`graph.rs:1235`) repeats that for up to `MAX_ROTATIONS` steps. The other six traversals still have none: `Graph::lineage` (`:2584`), `Graph::depends_closure` (`:2701`), `Graph::equivalence_class` (`:2767`), `Graph::undeclared_forks` (`:1875`), `Graph::signature_status` (`:1300`) and `Graph::is_signed_by` (`:1573`).
13. **§3.2 There are no property tests** (`crates/publet-graph/Cargo.toml`: proptest is not a dev-dependency). This is 0.6.2's finding 24, and the machine's "Worth considering" finding, judged to fall short as in 0.6.2. The crate states invariants that suit property tests, and 0.7.0 adds one: whatever order links, keys and signatures are inserted in, `rotated_from` gives the same answer. `two_links_or_a_link_beside_rotates_do_not_count` checks two orders of two links by hand.
14. **§3.4 Only 6 of 78 tests say what they cover.** This is 0.6.2's finding 25. The two new tests in `tests/graph.rs` carry true `// covers:` comments (see §3.4 under Judged rules). The other 72 still carry none, so `TESTING.md` lists tests against only 8 of its 209 items.
15. **§4.1 Two readers of untrusted input have no fuzz target.** This is 0.6.2's finding 26. `attest::Attested::read` (`src/attest.rs:224`) still has none, and `SECURITY.md` says so. The typing that `Graph::insert` and `load` apply to every object a corpus supplies is reached in part by the new `domain_records` target. That target runs `publet_domain::signature_graph`, which loads generation, `sig`, `key` and `key-link` objects through `publet_graph::load::from_objects_quietly`. It builds no key or key-link object, though (`fuzz/fuzz_targets/domain_records.rs:6`: "No signature here is by a key"). So the new link reading in `rotated_from` is not fuzzed, and neither is the typing of `ProseClaim`, `Relation`, `Annotation`, `Document` and the rest.
16. **§7.1 `SECURITY.md` gives publet-graph's supported releases as "the latest 0.6.x"** (`SECURITY.md:23`, shipped as `crates/publet-graph/SECURITY.md` and rendered as `_documentation::security`). After this release, 0.6.x is no longer the latest, and the same file says that "Below 1.0 there are no backports". So the 0.7.0 package would tell a reporter that its own line is not the supported one. What to support is a policy, for a person to decide. "the latest 0.7.x", or "the latest" as for publet-core, would match the no-backport sentence. `SECURITY.md` is in the scope of §7.1 and §10.1 for this crate and for publet-lint, so run `pubrules audit prepare` for both again after editing it. publet-domain and publet-net, also going to 0.7.0, have the same row.
17. **§10.1 Writing.** This is 0.6.2's finding 28, unchanged. Semicolons join two ideas at `src/graph.rs:448`, `:493`, `:1818`, `:1921`, `:1972` and `:2092`, and at the other places listed under §10.1. The crate root (`src/lib.rs:4`) still says the crate "implements Sections 5 through 9 of the specification". Its items also implement Sections 4.4, 10.5, 10.6, 11.6, 15 and 18.8, and 0.7.0's `KEY_LINK` is more of 10.5.

## Worth considering

18. **§2.1 examples use `?`** (`crates/publet-graph/src/assumption.rs:107`). `Assumption::from_object`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
19. **§2.1 examples use `?`** (`crates/publet-graph/src/assumption.rs:198`). `Triage::from_object`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
20. **§2.1 examples use `?`** (`crates/publet-graph/src/lint.rs:52`). `check`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
21. **§2.1 examples use `?`** (`crates/publet-graph/src/lint.rs:108`). `check_in`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
22. **§2.1 examples use `?`** (`crates/publet-graph/src/personhood.rs:172`). `Attestation::from_object`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
23. **§2.1 examples use `?`** (`crates/publet-graph/src/singular.rs:451`). `Graph::singular_location`'s example unwraps; the standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden (it returns no `Result`: `?` on an `Option` needs `.ok_or(...)`, so this may be the clearer choice).
24. **§2.2 The hidden `key_object` and `sig_object` helpers do not say where they are shown.** This is 0.6.2's finding 35, unchanged. In 7 examples in `src/graph.rs` these helpers' bodies are hidden: `rotated_from`, `continues_key`, `signature_statuses`, `signatures_of`, `is_signed_by`, `set_attested` and `set_legacy_cutoff_passed`. Each helper's visible comment says what it builds but not where to see it built. The construction is visible in `Graph::signature_status`'s example and in `key_of`'s.
25. **RS-DOC-01: `_documentation` has no `changelog` page** (`crates/publet-graph/src/lib.rs:53-66`). This is 0.6.2's finding 38. `crates/publet-graph/CHANGELOG.md` now exists, the `include` list names it, and `cargo package` ships it. Adding `pub mod changelog {}` with `#[doc = include_str!("../CHANGELOG.md")]` closes it. `make doc` passes without it.
26. **The key-link path has no example, and one of its cases has no test** (`src/graph.rs:1058-1115`, `tests/graph.rs`). `rotated_from`'s example shows only a rotation through `rotates`. The link path is shown only in the two new tests, which is what RS-DOC-04 requires. Neither test shows that a link only one key signed, naming a different earlier key, leaves a counted link standing. The docs promise that case and the code keeps it (`graph.rs:1157-1162` skip the link before `found` is read, `:1163`), but nothing checks it. A third case in `two_links_or_a_link_beside_rotates_do_not_count` would pin it.
27. **The `changed` record is looser than the code** (`corpus/publets/pkg.publet-graph/unreleased/20261231T092504Z-a-key-made-without-rotates-continues-the.json`). It says "two links naming different earlier keys … count for nothing". Only two links that both keys signed do. An unsigned link counts for nothing and cancels nothing. The generated CHANGELOG, rendered once finding 25 is fixed, will carry this sentence. "two links both keys signed, naming different earlier keys" would match the code and Section 10.5. The record is pubrel's, so this audit left it unedited.

## Judged rules

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met, apart from finding 24. 0.6.2's verdict stands for every file but `graph.rs` and `lib.rs`. In `graph.rs`, 0.7.0 adds no example and changes none: `rotated_from`'s example is as it was, and `KEY_LINK`, a constant, has none. So the 0.6.2 reading holds there too. Every hidden line is `# Ok::<…>(())` or a helper body, each helper is declared on a visible line with a comment saying what it builds, and the `key_object` and `sig_object` bodies are still hidden without saying where they are shown (finding 24, was 0.6.2's 35). `lib.rs` changed only in its `pub use` list and has no example.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met, apart from finding 35. In every example in the crate, the only hidden lines at the example's top level are `# Ok::<…>(())` and the braces of helper bodies. `graph.rs` hides the bodies of small helpers (`add` 24 times, `build` 8, `key_object` 7, `sig_object` 7), which accounts for all 377 hidden body lines. Each helper is declared in a visible line with a comment saying what it builds, so a reader can tell where every name in the visible lines comes from, and the steps each example is about stay visible. Each hidden body repeats a construction that another example in the same file...
- `crates/publet-graph/src/graph.rs:82`: `LineageView::is_branched`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:655`: `Graph::cids`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:689`: `Graph::object`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:754`: `Graph::documents`'s example hides 12 setup line(s), from `#     let items = cites`
- `crates/publet-graph/src/graph.rs:793`: `Graph::anchor`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:829`: `Graph::anchors`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:866`: `Graph::annotations_of`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:908`: `Graph::is_retracted`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1003`: `Graph::supersedes_is_felicitous`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1066`: `Graph::rotated_from`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1184`: `Graph::continues_key`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1261`: `Graph::signature_status`'s example hides 4 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1318`: `Graph::signature_statuses`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1441`: `Graph::signatures_of`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-graph/src/graph.rs:1521`: `Graph::is_signed_by`'s example hides 18 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- and 18 more examples with hidden setup
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Falls short: finding 11, 0.6.2's finding 22, unchanged. 0.7.0 adds no function that returns a `Result`. `rotated_from` returns an `Option` and `KEY_LINK` is a constant. `validate`, `partition` and `singular_path` did not change, so their `# Errors` sections are still imprecise. The other 20 are still exact against the code.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short: finding 22. All 23 public functions that return a `Result` have an `# Errors` section, and 20 of them are exact against the code. That includes `Attested::read`, `Registry::verify`, `Graph::depends_closure` (it fails only when the closure reaches its start, as `publet_algorithms::graph::closure` does) and every `from_object` and `from_value`. The exceptions are `Graph::validate`, `partition` and `Graph::singular_path`. None is worded as a "fails only if" promise. The new `after_legacy_cutoff` returns no `Result`; its false sentence on unreadable dates is finding 3. Judged...
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. The new code in `rotated_from` and the private `linked_from` (`graph.rs:1117-1170`) has no indexing, `unwrap`, `expect` or arithmetic. Every value read from a link's body goes through `get`, `as_text` and `parse().ok()`, and a link that fails any step is skipped. The loop is bounded by the number of held objects, and `continues_key` still stops after `MAX_ROTATIONS`. So a cycle of links cannot make it run for ever. `make lint` (clippy, warnings are errors, with the workspace's `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` denied) passes.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing` and warns on `missing_panics_doc`, and `cargo clippy -p publet-graph --all-targets --all-features -- -D warnings` passes. A search of non-test code found no `assert!`, `unreachable!` or `todo!`. The arithmetic on wire values is safe: - `Attested::read` compares counts as `u64`. - `Edition`'s family sum (`quantity.rs:1156`) adds three counts already matched to list lengths. - `undeclared_forks` divides only by a count of at least 1. Judged again after `0340bf4`: still met. The change adds no code tha...
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Falls short: finding 12, 0.6.2's finding 23, now with one more function. `rotated_from` used to look up one key object and check two signatures. For a key object without `rotates` it now scans every held object, and each candidate link costs two more scans. A reader who runs `continues_key` over a large corpus would want that said. A `# Platform behavior` section is still not needed: `linked_from` iterates a `BTreeMap`, so its order does not depend on the platform, and its answer does not depend on order at all.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short: finding 23. No item has a `# Complexity` section, though the graph's traversals are the crate's main work. A `# Platform behavior` section is not needed: `load::from_dir` sorts directory entries, and nothing else depends on the platform. Judged again after `0340bf4`: unchanged, still finding 23. No traversal's docs changed. The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. 0.7.0 adds no public value with a size, index or length. `KEY_LINK` is a `&str`, and `rotated_from`'s signature did not change. 0.6.2's reading of `Attested::len` and `Data::about` stands, since `attest.rs` and `data.rs` did not change.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `Attested::len` counts entries in an in-memory map. `Data::about`'s `usize` is a row index into the in-memory `rows`. Both index this machine's memory. Values read from the wire are kept as `u64`: `Attested::read` reads `count` and `number` with `uint` and compares them as `u64` (`attest.rs:234-263`), and `Tally` counts are `u64`. The other public `usize`s are `Attestation::entries` (counted locally when building), `Fact::row` (a row index) and the constants `MAX_ROTATIONS` and `CHUNK_ENTRIES`. Judged again after `0340bf4`: still met. The change adds no public value with a size, ...
- `crates/publet-graph/src/attest.rs:356`: `Attested::len` has `usize` in its signature: does the value index this machine's memory, or come from someone else?
- `crates/publet-graph/src/data.rs:244`: `Data::about` has `usize` in its signature: does the value index this machine's memory, or come from someone else?
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable, as in 0.6.2. publet-graph has no `testdata/` and no `tests/vectors.rs`. The key link is defined only by the publet specification (Section 10.5), so there is no other implementation or published suite to draw cases from. `make vectors-check` passes for the repository's `testdata/`.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Falls short: finding 13, 0.6.2's finding 24. The dev-dependencies did not change and there is still no property test. 0.7.0 adds an order-independence claim ("whichever loads first", `tests/graph.rs:1298-1299`) that a property test over insertion orders would check better than the two orders tried by hand. The `command_line.feature` changes in scope rework the command-line tools' help scenarios, which run binaries and test no item of this crate.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short: finding 24. There are no property tests and no proptest dev-dependency. The crate states order independence and closure invariants, and the new date reader takes any string. Judged again after `0340bf4`: unchanged, still finding 24. The dev-dependencies did not change. The README doctest is one more example, not a property test. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable, as in 0.6.2. No established crate implements the publet object graph or its key links. The dev-dependencies did not change.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short: finding 14, 0.6.2's finding 25. All six claims were read and are true. The four from 0.6.2 are unchanged. The two new ones:
- `tests/graph.rs:1250` (`a_link_signed_by_both_keys_continues_the_old_key`) claims `Graph::rotated_from` and `Graph::continues_key`. It asserts `rotated_from` is `None` with no signature, with the old key's alone, and with the new key's alone. It asserts `Some(old_key)` once both have signed, and `None` when both signed for `authored` instead of `rotation`. It asserts `continues_key` forward and not backward.
- `tests/graph.rs:1301` (`two_links_or_a_link_beside_rotates_do_not_count`) claims `Graph::rotated_from`. It asserts `None` for two counted links to different earlier keys in both load orders, and `Some(first)` for one link loaded before its keys. It asserts that a key object rotating from `first` still rotates from `first` beside a link to `second` that both keys signed. It also calls `continues_key`, which it does not claim. An unclaimed call is allowed.

Each test claims only items of `Graph`, which is in the crate's area. The other 72 tests still carry no comment.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short: finding 25. All four claims were read and are true. `tests/graph.rs:1053`'s test asserts `rotated_from`, `continues_key` and `supersedes_is_felicitous` before and after both keys sign. `:1129`'s test follows a two-rotation chain with `continues_key` and refuses a forged one through `rotated_from`. `:1196`'s test asserts `after_legacy_cutoff` at 2027-03-31 and 2027-04-01, and `signature_status` with `set_legacy_cutoff_passed` true and false, with and without `set_attested`. `src/singular.rs:736` tests `segment`. But 72 of the 76 tests carry no comment. Judged again after `...
- `crates/publet-graph/src/singular.rs:736`: // covers: segment
- `crates/publet-graph/tests/graph.rs:1053`: // covers: Graph::rotated_from, Graph::continues_key, Graph::supersedes_is_felicitous
- `crates/publet-graph/tests/graph.rs:1129`: // covers: Graph::continues_key, Graph::rotated_from
- `crates/publet-graph/tests/graph.rs:1196`: // covers: Graph::set_legacy_cutoff_passed, Graph::set_attested, Graph::signature_status, after_legacy_cutoff
- `crates/publet-graph/tests/graph.rs:1250`: // covers: Graph::rotated_from, Graph::continues_key
- 6 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short: finding 15, 0.6.2's finding 26. 0.7.0 adds one more reader of corpus content: `linked_from` reads `from` and `to` out of any `key-link` object in the graph. It parses no bytes itself, and it skips anything it cannot read (§2.4). Since 0.6.2, `fuzz/` gained `domain_records` and `wire_unpack`. `domain_records` reaches `publet_graph::load::from_objects_quietly` through `publet_domain::signature_graph`, but it builds no key or key-link object, so it does not reach the link reading. `Attested::read` still has no target.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Falls short: finding 16, new for 0.7.0. `SECURITY.md` changed since 0.6.2. It gained supported-versions rows for publet-domain and publet-net, and links their `SUPPLY-CHAIN.md` files. Its fuzzing paragraph now names the domain records and the wire stream, whose targets exist (`fuzz/fuzz_targets/domain_records.rs`, `wire_unpack.rs`). It still says the attestation reader has none, which is true. It still says how to report privately (`SECURITY.md:3-12`) and lists the five bugs fuzzing found. The machine matched each check it names to `ci.yml`, whose changes since the tag are pins (`rust-ci.yml` v0.86.0, pubrel v0.11.4), a `rules` functional target and the tool tag. But its publet-graph row says "the latest 0.6.x", which is wrong for a 0.7.0 package that ships this file (finding 16).

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `crates/publet-graph/SECURITY.md:35`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:40`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:44`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:47`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:47`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:47`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:74`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-graph/SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short: finding 17, 0.6.2's finding 28. 0.7.0's new docs were read. `KEY_LINK`'s and `rotated_from`'s link paragraphs were imprecise about which links cancel. This audit rewrote them (see the introduction), and they now name the kind, the fields, the purpose and the section, one idea to a sentence. The machine's hit on the new `linked_from` docs was fixed in the same edit. The other hits in `graph.rs` are the ones 0.6.2 listed, at shifted lines. `SECURITY.md`'s new sentences are plain, and its old semicolon on pubsign's fuzzing is now two sentences. The crate root still says "Sections 5 through 9". The changes record's looser wording is finding 27.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.2, so to judge again: `SECURITY.md`, `crates/publet-graph/SECURITY.md`, `crates/publet-graph/src/graph.rs`, `crates/publet-graph/src/lib.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short: finding 28. The README lines listed below belong to the repository README, which is outside this crate. The crate's own docs have the same habit of joining two ideas with a semicolon, and the crate root names its sections inexactly. The new cutoff docs (`graph.rs:122-139`, `:1570-1573`) are plain and specific, apart from the false sentence in finding 3. The crate has no "simply", "just" or marketing words. Judged again after `0340bf4`: still falls short, finding 28, plus finding 36's false claim. The new README and `_documentation` docs are otherwise plain and specific, w...
- `crates/publet-graph/src/assumption.rs:15`: two ideas joined by a semicolon
- `crates/publet-graph/src/assumption.rs:142`: two ideas joined by a semicolon
- `crates/publet-graph/src/attest.rs:44`: two ideas joined by a semicolon
- `crates/publet-graph/src/document.rs:19`: two ideas joined by a semicolon
- `crates/publet-graph/src/document.rs:654`: two ideas joined by a semicolon
- `crates/publet-graph/src/graph.rs:448`: two ideas joined by a semicolon
- `crates/publet-graph/src/graph.rs:493`: two ideas joined by a semicolon
- `crates/publet-graph/src/graph.rs:1818`: two ideas joined by a semicolon
- `crates/publet-graph/src/graph.rs:1921`: two ideas joined by a semicolon
- `crates/publet-graph/src/graph.rs:1972`: two ideas joined by a semicolon
- `crates/publet-graph/src/graph.rs:2092`: two ideas joined by a semicolon
- `crates/publet-graph/src/personhood.rs:6`: two ideas joined by a semicolon
- `crates/publet-graph/src/personhood.rs:38`: two ideas joined by a semicolon
- `crates/publet-graph/src/quantity.rs:51`: two ideas joined by a semicolon
- `crates/publet-graph/src/singular.rs:22`: two ideas joined by a semicolon
- `crates/publet-graph/src/view.rs:928`: two ideas joined by a semicolon
- `crates/publet-graph/src/view.rs:932`: two ideas joined by a semicolon
- `crates/publet-graph/src/view.rs:1036`: two ideas joined by a semicolon
<!-- /rule -->

## Carried from 0.6.2

<!-- rule 5.5 carried -->
### §5.5 The README is short and different from the crate docs (carried from 0.6.2)

Verdict: Met, after a change this audit made. 0.6.2's report ended with the rule met: the crate has its own short README, different from the crate docs. The README's Usage line still said `publet-graph = "0.6"`, which below 1.0 Cargo reads as `<0.7.0`, so a reader of 0.7.0's README would have got 0.6.2, without key links. It now says `publet-graph = "0.7"`. The README's example builds a claim and reads it back, which 0.7.0 still does.
<!-- /rule -->

## Sections met

- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings. Run again for this judgement from `cargo package --no-verify -p publet-graph -p publet-lint`, unpacked outside the repository. The packaged `Cargo.lock` pins publet-lint 0.6.2 with this tree's checksum, which differs from crates.io's 0.6.2 because this tree adds publet-lint's `_documentation`. So cargo refused that lock ("checksum for `publet-lint v0.6.2` changed between lock files"). That is a release-order effect: release publet-lint 0.6.3 first, as `pubrel` cuts it, and the lock matches. Built without that lock, against crates.io's publet-core 0.3.1, publet-algorithms 0.3.0 and publet-lint 0.6.2, the docs build with no rustdoc warnings. Nightly cargo also prints the manifest note `explicit package.readme can be inferred`, on the `readme` line Cargo writes into the packaged manifest, as in 0.6.2.
- **RS-PKG-01, `make publish-check`: met once publet-lint 0.6.3 is published first.** `cargo publish --dry-run --locked --allow-dirty -p publet-lint -p publet-graph` passes, with publet-graph verified against the package of publet-lint. The caller checked the whole set (`-p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli`), which passes too.
- **§2.4 `# Panics`, §2.7 word size, §3.1 test vectors, §3.3 oracles:** met (see Judged rules).
- **RS-DOC-04, an example for every public function:** 152 of 152, by `make doc-coverage-check`. `KEY_LINK` is a constant, and `TESTING.md` is current.
- **RS-VER-01:** the one `changed` record makes this 0.7.0, a breaking bump below 1.0. `rust-version` stays 1.88, and `make msrv` builds the crate on it.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 209 items, 152 functions, 292 hidden setup line(s) |
| `cargo doc -p publet-graph --no-deps` | pass |
| `cargo clippy -p publet-graph --all-targets` | pass |
| `cargo test --doc -p publet-graph` | pass (153 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-graph` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.88 check --locked -p publet-graph` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement, after the doc changes:** `cargo test -p publet-graph` | pass: 33 + 5 + 33 + 7 tests, 153 doctests |
| `RUSTDOCFLAGS="-D warnings" cargo doc -p publet-graph --no-deps` | pass (the new `[`Graph::rotated_from`]` link resolves) |
| `make lint`, `make doc` | pass |
| `make doc-coverage-check`, `make supply-chain-check`, `make vectors-check`, `make msrv` | pass |
| docs.rs build, from `cargo package --no-verify -p publet-graph` unpacked in a scratch directory | packaged lock refused (publet-lint 0.6.2 checksum, a release-order effect); pass with no rustdoc warnings against crates.io's dependencies |
| `cargo publish --dry-run --locked --allow-dirty -p publet-lint -p publet-graph` (`CARGO_TARGET_DIR=target/publish-check`) | pass |
| `cargo info publet-lint`, `cargo info publet-graph` | crates.io has publet-lint 0.6.2 (`rust-version` 1.88) and publet-graph 0.6.2 |
| `git grep -i readme origin/main -- '*.rs'` in pubrel at `09a48b3` | no code rewrites a README's Usage line (finding 1) |
| `linked_from` against Section 10.5 (`specification.md:2341-2356`) | matches, read line by line. The case in finding 26 was read in code, not run. |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "ad53d486cae9e209a7acfe590ed227f34d827c5c",
 "files": {
  "each:docs": {
   "SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319",
   "crates/publet-graph/README.md": "a616546ede1aa4525ea180112332fc1324ea625e997a7e8458bfc6ba8ca22889",
   "crates/publet-graph/SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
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
   "crates/publet-graph/src/graph.rs": "92f7e25c57107fcb052f0c6d0a632801405b7fccd9a87457fae477263c72562e",
   "crates/publet-graph/src/lib.rs": "0bb3cb002fff2f9243b3cdf935c884a213af4cc9cd0a6fa1a7923dc291f0982d",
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
    "tests": "757d312babebf278cf3c2967075964170ac23d729576940039bda6fdbefcc18e"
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
    "tests": "757d312babebf278cf3c2967075964170ac23d729576940039bda6fdbefcc18e"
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
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "6db7af704e8428eda83ddccb0355323de0fceff49bac12c59553e2e813c3d81a",
    "readme": "a616546ede1aa4525ea180112332fc1324ea625e997a7e8458bfc6ba8ca22889"
   },
   "status": "carried",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "b53f9e472c09aedcd84bd53ce61a246e01572d743fffa2cb6df01bd915098d3b",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c075d476f6099ac5db45f467aef73c3c8adf2e6a67b755b57ec72ef1fb0cbb05",
    "workflows": "98f4d063de92f97c22afc7e234e9989524c52086e98b833d4412e64adda7964e"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
