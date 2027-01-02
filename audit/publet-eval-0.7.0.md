---
package: publet-eval
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: 945a614496d95aa109bca4ea85c768cb287ef450
last-release: none
---

# Quality audit: publet-eval 0.7.0

Prepared by `pubrules audit prepare` at `945a614` plus uncommitted changes, against the Rust crate standard named above. publet-eval is a library. 0.7.0 is the version to release (`pubrel next --package publet-eval`), after no earlier release.

The header says "last-release: none", but crates.io has publet-eval 0.6.1, released with the rest of the publet family and never audited. 0.6.1 builds on publet-graph 0.6, and its public functions take publet-graph's `Graph`, `ProseClaim` and `Class`. So publet-cli 0.11, which passes publet-graph 0.7 types, cannot be packaged against it. 0.7.0 is the same code on publet-graph 0.7, a breaking bump of a public dependency. No diff against 0.6.1 was read: every rule was judged against the crate as it is.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 13 rules that need judgement were then judged by Claude. That meant reading the crate's `src/`, `tests/`, `TESTING.md` and `Cargo.toml`, and the repository's `README.md`, `SECURITY.md`, `Makefile`, `release.json` and `fuzz/`, and running the checks listed at the end.

The first prepare found that none of the 12 public functions had an example. Each now has one. Writing them meant reading the code, and where that showed a doc to be imprecise, the doc was corrected (see Sections met). No finding blocks the release. publet-graph 0.7.0 is on crates.io (`cargo search publet-graph`), so the packaged crate builds, and its docs build as docs.rs builds them, against crates.io alone. This file should be committed with the release's changes.

## Blocks a release

None. The 12 RS-DOC-04 findings of the first prepare are fixed: see Sections met.

## Falls short of the standard

1. **§1.1 one sentence and an example** (`crates/publet-eval/src/lib.rs`). the crate docs have no runnable example before their first heading.
2. **§1.2 Overview** (`crates/publet-eval/src/lib.rs`). the crate docs have no Overview section.
3. **§1.4 Examples** (`crates/publet-eval/src/lib.rs`). the crate docs have no Examples section.
4. **§1.5 Why this crate?** (`crates/publet-eval/src/lib.rs`). the crate docs have no Why this crate? section.
5. **§1.6 Related crates** (`crates/publet-eval/src/lib.rs`). the crate docs have no Related crates section.
6. **§1.7 Crate features** (`crates/publet-eval/src/lib.rs`). the crate docs have no Crate features section.
7. **§1.8 Minimum Rust version** (`crates/publet-eval/src/lib.rs`). the crate docs have no Minimum Rust version section.
8. **§1.9 Versioning** (`crates/publet-eval/src/lib.rs`). the crate docs have no Versioning section.
9. **§1.3 a map of the page** (`crates/publet-eval/src/lib.rs`). no line before Examples links to the page's sections.
10. **§5.1 Cargo.toml** (`crates/publet-eval/Cargo.toml`). `documentation` is not set.
11. **§5.1 Cargo.toml** (`crates/publet-eval/Cargo.toml`). `keywords` is not set.
12. **§5.1 Cargo.toml** (`crates/publet-eval/Cargo.toml`). `categories` is not set.
13. **§5.1 Cargo.toml** (`crates/publet-eval/Cargo.toml`). there is no explicit `include` list.
14. **§5.1 Cargo.toml** (`crates/publet-eval/Cargo.toml`). `[package.metadata.docs.rs]` does not set `all-features = true`.
15. **§5.1 Cargo.toml** (`crates/publet-eval/Cargo.toml`). `[package.metadata.docs.rs]` rustdoc-args lack `--generate-link-to-definition`.
16. **§5.5 The crate has no README** (`crates/publet-eval/`). `cargo package --list -p publet-eval` ships none, so crates.io shows no README for publet-eval. The machine read the repository's `README.md`, which describes the whole of publet and is not this crate's README. The standard asks for a short README with a Documentation link, Usage, one example, Minimum Rust version and Security. RS-DOC-02 asks that its example run as a doctest. This replaces the machine's two findings on `README.md`.
17. **RS-DOC-01: there is no `_documentation` module** (`crates/publet-eval/src/lib.rs`). docs.rs renders no `testing`, `supply_chain`, `security` or `changelog` page for the crate. `make doc` passes, since it builds the docs without looking for the module.
18. **RS-PKG-01: the package ships no licence file** (`crates/publet-eval/Cargo.toml`). `license` is Apache-2.0, from the workspace (`Cargo.toml:8`), but `cargo package --list -p publet-eval` lists 12 files and no `LICENSE`. publet-graph, publet-net and five other crates have their own (`crates/publet-graph/LICENSE`).
19. **§6: the make targets do not check publet-eval** (`Makefile:94`). `PUBLISHED` leaves publet-eval out, so `make doc-coverage-check`, `make supply-chain-check`, `make publish-check` and `make msrv` pass without reading it. The checks were run for this crate by hand instead (see Checks run). `pubrules doc-coverage --check publet-eval`, `cargo publish --dry-run --locked -p publet-eval` and `cargo +1.98 check --locked -p publet-eval` pass. Adding publet-eval to `PUBLISHED` is a change to the Makefile, for a person.
20. **RS-SUP-02: there is no `SUPPLY-CHAIN.md`** (`crates/publet-eval/`). `make supply-chain` writes one only for the crates in `SUPPLY_CHAIN_CRATES`, which is `PUBLISHED` (`Makefile:96`, finding 19). So `make supply-chain-check` passes without one.
21. **RS-VER-03: the public API is not checked against the last release** (`release.json:78-88`). publet-eval's entry has no `"semver-checks": true`, which publet-core, publet-algorithms, publet-graph, publet-lint, publet-domain and publet-net have. So pubrel does not compare 0.7.0's API with 0.6.1's. 0.7.0 is recorded as breaking anyway, since its public functions move to publet-graph 0.7's types. A person decides whether to turn it on.
22. **§7.1 `SECURITY.md` does not name publet-eval** (`SECURITY.md:20-27`, `:55-61`). The supported-versions table lists eight packages, and the supply-chain paragraph links seven crates' `SUPPLY-CHAIN.md`, but not publet-eval. Which versions are supported is a decision for a person. The rows for publet-graph, publet-lint, publet-domain, publet-store and publet-net say "the latest 0.y.x".
23. **§3.2 No test uses proptest** (`crates/publet-eval/Cargo.toml`: proptest is a dev-dependency). No file in `tests/` names it. The crate states invariants that suit property tests, and checks each with fixed inputs. A disconnected subgraph receives no weight "at any size" (R7), and the test tries one size, 500 keys (`tests/evaluation.rs:62`). Propagation does not depend on edge order, and the test tries one reversal (`:104`). A signer endorsing many paraphrases counts once (`:433`). Independence between reproductions does not depend on the order they were filed in (`gather.rs`, `independent_groups`).
24. **§3.4 Only 1 of 28 tests says what it covers** (`crates/publet-eval/tests/`). `tests/independence.rs:462` claims `evidence_for` and `unverified_evidence`, and the claim is true (see §3.4 under Judged rules). The other 17 tests in `tests/evaluation.rs` and 9 in `tests/independence.rs` carry none, so `TESTING.md` names tests against only 2 of its 21 items. Read against their names, they exercise what they say.
25. **§4.1 No fuzz target reaches publet-eval** (`fuzz/fuzz_targets/`). `Policy::from_object` reads a policy object from a corpus or a vector file. `evidence_for`, `unverified_evidence` and `trust_edges` read the bodies of annotations anyone may publish. publet-core's `object_parse` and `signature_verify` fuzz the bytes, but not how this crate reads the decoded values.

## Worth considering

26. **`reachable_within` takes a `policy` it never reads** (`crates/publet-eval/src/propagate.rs`, `let _ = policy;`). Its docs said it returns "keys reachable from the roots". They now say it returns the keys within `distance` hops of `start`, and that `policy` does not change the answer. Removing the parameter would be an API change, for a person.
27. **`Policy::from_object` accepts some out-of-range values silently** (`crates/publet-eval/src/policy.rs`). A `replication_floor` or `independence_distance` above `u32::MAX` is read as `u32::MAX`, where `iterations` is refused. A `decay_half_life_days` that is present but not a whole number turns decay off rather than failing with `BadField`. Its docs now say both. Whether either should be an error is a protocol decision, for a person.
28. **An unknown reproducibility class reads as `Open`** (`crates/publet-eval/src/gather.rs`, `reproducibility_of`, `.unwrap_or_default()`). A claim whose `reproducibility.class` is misspelled, for example `"restricted "`, is evaluated as `Open`, so it can reach `accepted` where `Restricted` would cap it. `evidence_for`'s docs now say so. Whether an unknown class should instead count as the most restrictive is a protocol decision, for a person.

## Judged rules

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met. The four examples in `gather.rs` hide the body of one helper, `add`, and nothing else but the error plumbing. `add` is declared on a visible line, with a comment saying what it builds and that `Graph::insert`'s example in publet-graph builds the same thing in full, which it does. Every other name in the visible lines comes from a visible `use` or `let`. The key object, the signature and the `sig` object that make evidence count are built in full, visibly, in `evidence_for`'s and `trust_edges`'s examples. The other eight examples hide nothing but `# Ok::<…>(())`.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- `crates/publet-eval/src/gather.rs:53`: `unverified_evidence`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-eval/src/gather.rs:149`: `evidence_for`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-eval/src/gather.rs:422`: `class_of`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
- `crates/publet-eval/src/gather.rs:768`: `trust_edges`'s example hides 6 setup line(s), from `#     let mut builder = Object::builder(kind, &author.to_string()).cre`
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met, after this review. `Policy::from_object` is the only public function that returns a `Result`. Its `# Errors` said it fails if a field is "outside the bounds the specification sets", but only `iterations` has a bound. It now lists each error in the order the code checks for it, including that `found` is `u32::MAX` for an `iterations` above `u32::MAX`. Its docs now also say what it reads without an error: a `replication_floor` or `independence_distance` above `u32::MAX` is read as `u32::MAX`, and a `decay_half_life_days` that is not a whole number leaves decay off (finding 27). No error is a promise beyond what the code does, so none is worded "fails only if".

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met, after this review. `propagate` and `propagate_within` call publet-algorithms' functions of the same names, whose `# Panics` sections say they panic only with negative weights or when decay overflows `i128`. Each now has a `# Panics` section that says so and links them. `evaluate` calls `Fixed6::mul_div` and `Fixed6::ratio`, which panic only when a denominator is exactly `Fixed6::from_scaled(-1)`. That needs a negative weight in `weights`, since every sum `evaluate` takes is of values from that map and `Fixed6`'s `+` and `Sum` saturate. Its docs now say so. Nothing else can panic. `trust_edges` and `Policy::from_object` multiply a `u64` by `SCALE` in `i128`, which cannot overflow. `tally`'s counts are `u32`, and overflow only past 2^32 reproductions of one claim. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and `make lint` passes.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met, after this review. The traversals now have a `# Complexity` section. `unverified_evidence` and `trust_edges` read every held object once, and check the signature of each object that bears with `Graph::is_signed_by`, which reads every held object again (`graph.rs:1747-1762`). `evidence_for` is O(N × (A + D) + A²) for N held objects, A annotations on the target and D disputes of it. That counts the signature checks, each reproduction's scan for its author's affiliations, and the pairwise comparison in `independent_groups`. `propagate`, `propagate_within` and `reachable_within` give the cost of the publet-algorithms functions they call, whose `# Complexity` sections were read. `class_of` is one map lookup. A `# Platform behavior` section is not needed. All arithmetic is `Fixed6`, an `i128`, and every collection is a `BTreeMap` or `BTreeSet`. `make guard-floats` (publet-eval among its 3 crates) and `make guard-eval` pass and enforce that.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. No public item takes or returns a `usize`. Counts are `u32` (`Reproductions`, `Policy::replication_floor`, `Policy::independence_distance`, `reachable_within`'s `distance`). The policy's values are read from the wire as `u64` and narrowed with `u32::try_from`, saturating or refusing (finding 27). The only `usize`s are private: `independent_groups` counts in-memory reproductions, and `tally` converts that count to a `u32`, saturating.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. publet-eval has no `testdata/` and claims no independent source. What it computes, Section 11 of the publet specification, has no other implementation or published suite. The evaluation vectors in `vectors/eval/` are this implementation's own output, pinned by `make guard-eval` (it passes: 13 vectors). They guard against drift, and are not independent. The fixed-point arithmetic and propagation it builds on are publet-algorithms', whose `testdata/` holds that crate's vectors.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Falls short (finding 23). proptest is a dev-dependency, but no test uses it. The crate states invariants that suit property tests, and tests each with fixed inputs.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements the publet specification's Section 11 standing rules. Personalized PageRank is a general algorithm, but this crate does not implement it. It calls publet-algorithms, where any comparison with another implementation would belong.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Falls short (finding 24). The one claim is true. `a_reproduction_its_author_did_not_sign_is_not_counted_and_is_named` (`tests/independence.rs:462-487`) calls `evidence_for`, asserts that the unsigned reproduction is not counted, and calls `unverified_evidence`, asserting that it names that reproduction. The other 27 tests carry no `// covers:` comment.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- `crates/publet-eval/tests/independence.rs:462`: // covers: evidence_for, unverified_evidence
- 1 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short (finding 25). No fuzz target reaches publet-eval: none of the eight targets in `fuzz/` names `publet_eval`. `Policy::from_object` reads a policy object's body, which comes from a corpus or a vector file (`bin/pub-eval/src/main.rs:85-89`, `porcelain/src/why.rs:47`). `evidence_for`, `unverified_evidence` and `trust_edges` read the bodies of annotations anyone may publish. The bytes of these objects are parsed and verified by publet-core, under `object_parse` and `signature_verify`. But how this crate reads the decoded values, and that no value makes it panic, is not fuzzed.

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

Verdict: Falls short (finding 22). `SECURITY.md` says how to report privately, which checks run on each pull request, nightly and at each release, and the five bugs fuzzing found. That part is met. It does not name publet-eval: there is no supported-versions row for it (`SECURITY.md:20-27`), and no link to a `SUPPLY-CHAIN.md`, which the crate does not have (finding 20). The package ships no `SECURITY.md` either, as it ships no README.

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

Verdict: Met, after this review. The machine's hits are all in the repository's `README.md`, not in this crate's documentation. The crate's own docs joined two ideas with a semicolon in five places: the module docs of `gather`, `propagate` and `standing`, the re-export of `Fixed6` in `lib.rs`, and `Evidence::assessments`. Each is split. `reachable_within` said it returns "keys reachable from the roots". It returns the keys within `distance` hops of `start`, and never reads `policy` (finding 26). It now says that. `trust_edges`, `class_of`, `unverified_evidence` and `Reproducibility::from_id` now say exactly what they return. The crate root's claim that a dependency guard keeps evaluation free of clocks, randomness and I/O was checked: `make guard-deps` passes, with publet-eval among the 10 crates it constrains. Nothing planned is written as done.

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
- and 3 more
<!-- /rule -->

## Sections met

- **Fixed before release (were 12 findings, blocking): RS-DOC-04.** Each of the 12 public functions has an example, as a doctest that asserts what it shows. Most show a refusal or a boundary too. An unsigned verdict does not count until its `sig` object is added (`evidence_for`), and is named by `unverified_evidence` for its target and for `None`, but not for another claim. An unsigned `trusts` annotation declares no edge (`trust_edges`). A key that is not a held claim has no class (`class_of`). `Policy::from_object` refuses 201 iterations. Weight reaches no key the root has no path to (`propagate`). A subject-confined edge applies only on its subject (`propagate_within`). Zero hops reach only `start` (`reachable_within`). An identifier in the wrong case is not read (`Reproducibility::from_id`). `evaluate` gives `Accepted`, `Unreplicated`, `NotTruthApt` and `Contested` for one set of weights, and shows that a key with no weight changes nothing. `cargo test -p publet-eval --doc` runs 12, and all pass. `crates/publet-eval/TESTING.md` said "0 of 11 functions have examples" and named no covering test. Regenerated with `.venv/bin/pubrules doc-coverage publet-eval`, it says 12 of 12, and `--check` passes.
  What the findings said: `unverified_evidence`, `evidence_for`, `class_of` and `trust_edges` (`crates/publet-eval/src/gather.rs:33`, `:70`, `:287`, `:588` at `945a614`), `Policy::from_object` (`policy.rs:87`), `propagate`, `propagate_within` and `reachable_within` (`propagate.rs:49`, `:60`, `:66`), and `Reproducibility::from_id`, `Reproducibility::id`, `Outcome::id` and `evaluate` (`standing.rs:34`, `:46`, `:92`, `:191`) had no example.
- **Docs corrected with the examples.** `# Errors` of `Policy::from_object` (§2.3). `# Panics` on `propagate`, `propagate_within` and `evaluate` (§2.4). `# Complexity` on `unverified_evidence`, `evidence_for`, `trust_edges`, `propagate`, `propagate_within` and `reachable_within` (§2.5). `reachable_within`'s description, which named the roots where the code reads `start` (finding 26). `trust_edges` now says that only signed annotations count, how the weight is read, and that the first annotation per pair counts. `unverified_evidence` now lists which objects bear. `evidence_for` now says that only signed evidence counts, and how an unknown reproducibility class is read (finding 28). `class_of`, `Reproducibility::from_id`, `Reproducibility::id` and `evaluate` now say exactly what they return. Five sentences split (§10.1).
- **§5.4 docs.rs build:** met. Built from `cargo package --no-verify -p publet-eval`, unpacked outside the repository, on nightly with docs.rs's flags, the docs build with no warnings, against crates.io's publet-graph 0.7.0 (the unpacked crate's `Cargo.lock` names the registry).
- **RS-PKG-02 and §5, publish-check:** `cargo publish --dry-run --locked -p publet-eval` passes on its own, against crates.io's publet-graph 0.7.0. No release-order caveat applies. pubrules.mk's `publish-check` builds in `target/publish-check`, but does not package publet-eval (finding 19).
- **§2, examples:** every example uses `?`, with the error plumbing hidden, except the three in `propagate.rs`, which use no `?` and hide nothing.
- **§2, error types:** `PolicyError` is `#[non_exhaustive]`, and each variant is documented. `Reproducibility` and `Outcome` are `#[non_exhaustive]` too.
- **§1.8 and §6, MSRV:** `cargo +1.98 check --locked -p publet-eval` passes on the workspace's `rust-version`, 1.98. The crate docs do not state it (finding 7), and `make msrv` does not build it (finding 19).
- **§5, include:** there is no `include` list to anchor (finding 13).
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 21 items, 12 functions, 24 hidden setup line(s) |
| `cargo doc -p publet-eval --no-deps` | pass |
| `cargo clippy -p publet-eval --all-targets` | pass |
| `cargo test --doc -p publet-eval` | pass (12 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-eval` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p publet-eval` (MSRV) | pass |
| `make doc-coverage-check` (the `PUBLISHED` crates, `Makefile:94`; publet-eval is not among them) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (the `PUBLISHED` crates; publet-eval is not among them) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| **Run for this judgement:** `cargo test -p publet-eval` | pass: 28 tests (18 in `evaluation.rs`, 10 in `independence.rs`), 12 doctests |
| `cargo clippy -p publet-eval --all-targets -- -D warnings` | pass |
| `make lint`, `make doc` | pass |
| `.venv/bin/pubrules doc-coverage --check publet-eval` | fail before this review (stale: 0 of 11 examples, no covering test); pass after regenerating `TESTING.md` |
| docs.rs build, by hand: `cargo package --no-verify -p publet-eval`, unpacked in a scratch directory, then `cargo +nightly doc --no-deps --all-features` with docs.rs's flags | pass, no warnings, against crates.io's publet-graph 0.7.0 |
| `cargo publish --dry-run --locked --allow-dirty -p publet-eval` | pass |
| `cargo +1.98 check --locked -p publet-eval` | pass |
| `cargo package --list -p publet-eval` | 12 files; no `LICENSE`, `README.md`, `SECURITY.md` or `SUPPLY-CHAIN.md` (findings 16, 18, 20) |
| `cargo search publet-graph`, `publet-eval` (crates.io) | 0.7.0 and 0.6.1 |
| `make guard-deps` | pass: 10 crates constrained (the crate root's claim, §10.1) |
| `make guard-eval` | pass: digest `014f9e6a936bf4bf` over 13 vectors (§3.1) |
| `make guard-floats` | pass: 3 crates, publet-eval among them (§2.5) |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request. No fuzz target reaches publet-eval (finding 25).
- **`make msrv`, `make publish-check`, `make supply-chain-check` for publet-eval:** they do not read it (finding 19). The first two were run by hand, as above. There is no `SUPPLY-CHAIN.md` to check (finding 20).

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
   "crates/publet-eval/src/gather.rs": "797da1bd97577bc517dd4ed28560f647598c95042f5a72c9ec0a6322d7cb8be1",
   "crates/publet-eval/src/lib.rs": "8db78d1d4c89e7c58fbb5ecb0ef97c0cf2726801f183b5518dae0eb5591a36a0",
   "crates/publet-eval/src/policy.rs": "d8641d3998fcde2f6d7307b7db3af681bf09708334256b38b1e6b13dfb9e6256",
   "crates/publet-eval/src/propagate.rs": "8a23e01eb15660243e4d896ff10b7f596e7aafadaafeda9a1c3f53badb5f576d",
   "crates/publet-eval/src/standing.rs": "41fadfa1e42c14b99036c602a6c6e2722b33bdaa9ce8f66e97bb5a3663163f38"
  }
 },
 "package": "publet-eval",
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
    "tests": "ce213f55ae6e4f1dfadad6e5ba1421aac61b25b539109c5fdf83202edf9c3da1"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "1907fd79150996326947dfa4ce6ed71ea4621bd4319e972a767d8704b42d488e"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "1907fd79150996326947dfa4ce6ed71ea4621bd4319e972a767d8704b42d488e",
    "tests": "ce213f55ae6e4f1dfadad6e5ba1421aac61b25b539109c5fdf83202edf9c3da1"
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
    "crate-docs": "c9101d92235e94212b832fc80d08b788f9a1477f714b2ea66407ae9329f900a4",
    "readme": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "79c67e81ddd83c6c4ab834c7a2196adac4ed0b9b323ac503b921a882633d03cf",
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
