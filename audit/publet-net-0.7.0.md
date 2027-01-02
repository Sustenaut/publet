---
package: publet-net
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a6817e70c1258467919293839e8f3dbbf21c3ae6
last-release: publet-net-v0.6.2
---

# Quality audit: publet-net 0.7.0

Prepared by `pubrules audit prepare` at `ad53d48` plus uncommitted changes, against the Rust crate standard named above. publet-net is a library. 0.7.0 is the version to release (`pubrel next --package publet-net`), after `publet-net-v0.6.2`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 12 rules that need judgement for this release were then judged by Claude for what changed since 0.6.2 (`git diff publet-net-v0.6.2..HEAD -- crates/publet-net`), reading the change to `src/sync.rs` and `src/server.rs`, the new `tests/linked.rs`, and the tests whose `// covers:` comments are new. 7 more verdicts are carried.

What this release changes is that a synchronization follows a key link (Section 10.5 of the specification), which Sustenaut/publet#234 added. `sync` takes in the link of a key that signed the domain's records, with both its rotation signatures, and counts only a link that both keys signed, by the rule of `publet_graph::Graph::rotated_from`. A node sends such a link with the key, and does not send one only begun. Two standing links to different earlier keys link nothing. The other unreleased changes are internal: tests, and the supply-chain record.

## Blocks a release

None. The two findings of the prepare, §5.4 and RS-PKG-01, are that publet-graph 0.7.0 is not on crates.io yet: see Sections met.

## Falls short of the standard

None. Reading it for this audit found that the `# Complexity` section of `sync` did not name the new step over key links, whose cost a peer chooses. The section now names it (`src/sync.rs`). The step cost the links times the objects that arrived; it now indexes what arrived once, so it grows with what the peer sent.

## Worth considering

1. **The `proof` route proves nothing to the client** (`crates/publet-net/src/server.rs`). carried from 0.6.2: Section 14.4 of the specification has it return an inclusion or absence proof. It returns the server's own finding and the root, without the path, so a client cannot check it. No client here calls it.
2. **A client waits and reads without limit** (`crates/publet-net/src/client.rs`). carried from 0.6.2: `Client` sets no timeout and no largest response, so a peer can hold a synchronization open, or fill the memory of the process. It cannot make a replica store anything wrong.
3. **§2.7 `usize` for a length from a peer** (`crates/publet-net/src/wire.rs`). carried from 0.6.2: `WireError::FrameTooLarge::size` is a `usize`. The length is a `u32` in the stream, so no value is lost on a 32-bit machine. A `u32` would say so, and is a breaking change.
4. **§4.1 the checks of `sync` as a whole** (`crates/publet-net/src/sync.rs`). carried from 0.6.2, and now including key links: each parser they call is fuzzed. What puts the results together, `links_of`, `link_stands` and `account_for` among it, is tested by example, not fuzzed.
5. **The newest records can be left out** (`crates/publet-net/src/sync.rs`). carried from 0.6.2: a peer that sends a domain up to an older generation is believed, unless the caller names the generation it wants. Section 14.1.2 has witnesses for this, and `sync` consults none.

The audit found that checking key links cost the number of links times the number of objects that arrived, a cost a peer chooses: `links_of` looked each link's keys up by hashing what arrived, and read every signature, once per link. It now indexes what arrived and the signatures by name once, so the step grows with what the peer sent (`src/sync.rs`, `links_of`); the sync scenarios and `tests/linked.rs` pass after the change.

0.6.2's finding 4, that the asynchronous tests had no `// covers:` comment, is fixed: every test now names what it covers.

## Judged rules

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met. No example changed: `sync`'s is the one the machine lists in `src/sync.rs`, at a new line. 0.6.2's verdict stands.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Seven examples hide the same 39 lines, `publish` and `serve`, and each says in a visible comment that they are in the crate's own example, where they are shown in full. What the others hide is a temporary directory, a store and the runtime. The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from. What the machine found: - `crates/publet-net/src/client.rs:78`: `Client::new`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns...
- `crates/publet-net/src/client.rs:78`: `Client::new`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:158`: `Client::with_proxy`'s example hides 1 setup line(s), from `# let _ = client;`
- `crates/publet-net/src/client.rs:215`: `Client::object`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:300`: `Client::declared_set`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:382`: `Client::pack`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:463`: `Client::delta`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:547`: `Client::checkpoints`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:630`: `Client::offer`'s example hides 9 setup line(s), from `# /// Serves a store on a free port, and returns its address.`
- `crates/publet-net/src/server.rs:40`: `Node::new`'s example hides 2 setup line(s), from `# let dir = tempfile::tempdir()?;`
- `crates/publet-net/src/server.rs:80`: `router`'s example hides 3 setup line(s), from `# async fn main() -> Result<(), Box<dyn std::error::Error>> {`
- `crates/publet-net/src/sync.rs:148`: `sync`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met. No public function's errors changed. A key link that does not stand links nothing, so a record its key signed is refused by `check_records` as `Refusal::Signature`. A link that arrived and accounts for nothing is `Refusal::NotInDomain`. Both are what arrived not being the domain, as `sync`'s section says, and both come before the first `put`. The new code in `server.rs` is in a private function, whose store errors are a 500 like the rest. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Every function that returns a `Result` has the section, and each was compared with the code. `object` and `unpack` name the conditions. `offer` says which statuses are not errors. `sync` says that a refusal leaves the store as it was, and that is so: every check comes before the first `put`. The reasons are the variants of `Refusal`, each documented. The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...". The machine found nothing to check her...
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. The new code has no indexing, `unwrap` or arithmetic. It compares, counts with `len`, and skips what does not parse. `cargo clippy -p publet-net --all-targets` passes under the workspace's denials. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Nothing can panic, so there is no section. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and clippy passes. The arithmetic on what a peer or a client sends was read. `latest` adds with `saturating_add`, `delta` adds to a number below another, and `unpack` adds lengths that it has compared with the largest object. The standard, section 2. Item documentation: **`# Panics`** wherever something can panic. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met, after a change to the docs. `sync`'s `# Complexity` did not name the new step over key links, It now does: the step indexes what arrived once, after a change this audit made, so it grows with what the peer sent. Nothing depends on the platform. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `sync` states its cost: it reads the whole store, and computes a root for each record from the genesis. Issue #208 is about the first. The other functions make one request, or one pass over their input. Nothing depends on the platform. The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. The change adds no size, index or length: a `Link` holds two identifiers as text. The rest is 0.6.2's verdict.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Generations are `u64` in `Client`, in the routes and in `Synced`. `Synced::stored` and `Synced::members` count what is in memory. `WireError::FrameTooLarge::size` holds a `u32` from the stream, and no value of it depends on the target (see Worth considering). The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machin...
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable, as for 0.6.2. The crate has no `testdata/` and claims no independent source. The routes and the stream are defined only by the publet specification.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met. 0.6.2's verdict stands: `tests/wire.rs` has the same three properties over random streams. Key links are tested by example in `tests/linked.rs`.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `tests/wire.rs` has three properties over random streams: what was packed is unpacked, a stream has one reading, and one cut inside a frame is refused. The history that `sync` replays has its properties in publet-domain. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. What the machine found: - proptest is a dev-dependency
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable, as for 0.6.2. No established crate implements this interface. The scenarios are the outside check of the stream.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest, tempfile, tokio
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. The three new claims in `tests/linked.rs`, `router, sync`, were read: each test serves a store with `router` and calls `sync`, and asserts what was stored or that it was refused. Of the claims added to the asynchronous tests, `Client::object, ClientError` on `other_bytes_than_those_asked_for_are_refused` and `sync, SyncError, Refusal` on `whatever_is_left_out_is_noticed` were read, and each test calls and matches what it names. 0.6.2's finding 4 is fixed.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. All seven claims were read against their tests, and each test calls what it names, except that the claim on `router` is met by reading its table of routes. The asynchronous tests have no comment (see Worth considering). The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area. To judge: is the claim true? What the machine found: - `crates/publet-net/src/wire.rs:97`: // covers: wire::pack, wire::unpack, WireError - `crates/publet-net/tests/sync...
- `crates/publet-net/src/wire.rs:97`: // covers: wire::pack, wire::unpack, WireError
- `crates/publet-net/tests/linked.rs:174`: // covers: router, sync
- `crates/publet-net/tests/linked.rs:197`: // covers: router, sync
- `crates/publet-net/tests/linked.rs:215`: // covers: router, sync
- `crates/publet-net/tests/sync.rs:94`: // covers: Client::delta, router
- 23 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. What the new code reads from a peer goes to `Object::parse` and `Cid`'s parser, which `object_parse` and `cid_parse` fuzz, and to `Graph::rotated_from` over a graph of verified objects. The functions that join these, `links_of` and `link_stands`, are private (Worth considering 4). The rest is 0.6.2's verdict.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. `wire_unpack` reads a stream and asserts that an accepted one packs to the same bytes. What the stream holds goes to `Object::parse`, `Generation::from_object`, `Manifest::from_object`, `replay`, `check_records` and `check_publisher`, which `object_parse` and `domain_records` fuzz. Checkpoints and the declared set are lines, and one that is not a number is passed over. The server reads identifiers with `Cid`, which `cid_parse` fuzzes, and integers. The checks that join these are in private functions (see Worth considering). The standard, section 4. Untrusted input: Every function...
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. `SECURITY.md` changed for this release only in its supported-versions table, where publet-net now says "the latest 0.7.x" (it said 0.6.x, which a 0.7.0 package would have got wrong), publet-store gained a row, and the list of `SUPPLY-CHAIN.md` files names publet-store. The rest is as at 0.6.2, and still true: the workflow changes since then move pinned versions only. It gives the private reporting route and a row for publet-net, says which check runs when, and lists the five bugs fuzzing found.

Judged again after `c941d76` (Sustenaut/publet#237), which changed `.github/workflows/change-notes.yml` after the commit this report first audited: its `propose` job now installs the cargo-public-api that the pinned pubdep reads with, and may run for 30 minutes instead of 20. That job only reports the changes a pull request could record; it is `continue-on-error` and runs none of the checks `SECURITY.md` names (cargo deny, cargo vet, OSV-Scanner, fuzzing), which still run from `ci.yml` as stated. The nightly's move of `integrations.yml` to v0.30.1 is a pin. The verdict stands.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `crates/publet-net/SECURITY.md:35`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:40`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:44`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:47`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:47`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:47`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:74`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:80`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met. The new docs, all on private items, are plain and name the section they follow. So are the sentences added to `sync`'s `# Complexity`. The semicolon the machine found still ends an entry of a list in `sync`'s module docs. The rest is 0.6.2's verdict.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. The sentences are plain, and each states one thing. The semicolon the machine found ends an entry of a list in `sync`'s module docs. Nothing planned is written as done. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done. What the machine found: - `crates/publet-net/src/sync.rs:17`: ...
- `crates/publet-net/src/sync.rs:17`: two ideas joined by a semicolon
<!-- /rule -->

## Carried from 0.6.2

<!-- rule 1.1 carried -->
### §1.1 One sentence on what the crate is for (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.2 carried -->
### §1.2 Overview (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.3 carried -->
### §1.3 A map of the rest of the page (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.4 carried -->
### §1.4 Examples (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.5 carried -->
### §1.5 Why this crate? (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 1.6 carried -->
### §1.6 Related crates (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`crate-docs:related`, `lock:related`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 5.5 carried -->
### §5.5 The README is short and different from the crate docs (carried from 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`readme`, `crate-docs`) changed since 0.6.2, whose report (`audit/publet-net-0.6.2.md`) gives the reasons.

Read again for 0.7.0: the README's Usage line said `publet-net = "0.6"`, which below 1.0 Cargo reads as `<0.7.0`, so a reader of 0.7.0's README would have got 0.6.2. This audit changed it to `"0.7"` (`crates/publet-net/README.md:22`); nothing else in the README changed.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-graph 0.7.0 is on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-net` failing, because crates.io's publet-graph 0.6.2 has no `KEY_LINK`, which `src/sync.rs` uses. Packaged together, as in the joint dry run under Checks run, all eight build, each against the packages of the others and not against the workspace. The release cuts publet-graph 0.7.0 and publet-domain 0.7.0 with this crate. Publish them first, in that order.
- **§5.4 docs.rs build: met once publet-graph 0.7.0 is on crates.io.** The packaged crate's docs fail against crates.io's publet-graph 0.6.2 with E0433, "could not resolve path `publet_graph::KEY_LINK`" (`src/sync.rs`, twice), for the same reason. Built with the packages of its siblings from the joint dry run, they give no warning.
- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, MSRV:** the section states 1.98 and the policy.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 20 items, 13 functions, 288 hidden setup line(s) |
| `cargo doc -p publet-net --no-deps` | pass |
| `cargo clippy -p publet-net --all-targets` | pass |
| `cargo test --doc -p publet-net` | pass (16 doctests) |
| crates.io: the newest release of each Related crates row | 2 asked: 0 newer |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | fails |
| `cargo publish --dry-run --locked -p publet-net` (with --allow-dirty: the tree has uncommitted changes) | fails |
| `cargo +1.98 check --locked -p publet-net` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo publish --dry-run --locked --allow-dirty -p publet-graph -p publet-store -p publet-domain -p publet-lint -p publet-net -p pub-serve -p pub-sync -p publet-cli` (before the versions are raised) | pass |
| `cargo +nightly doc --no-deps --all-features` in the packaged crate, with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` and publet-graph, publet-domain and publet-store patched to the packages that dry run made | pass, no warnings |
| `cargo test -p publet-net --doc`, after the change to `sync`'s docs | pass (16 doctests) |
| `cargo test -p publet-net --test linked` | pass (3 tests) |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "a6817e70c1258467919293839e8f3dbbf21c3ae6",
 "files": {
  "each:docs": {
   "SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9",
   "crates/publet-net/README.md": "8adeaf0e03d5b28f3410338b57626aca81082ae28dc1265064c8e2337f2c7a77",
   "crates/publet-net/SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-net/src/client.rs": "a9d7b22a9fdc0720f3884e1193f0cef02092fe901cb08499fd1e894ea8ff90dc",
   "crates/publet-net/src/lib.rs": "70f7fb6a0b00474816cc53f0b6b7a39da6c373ce4f1d86826c1371a483e82a9f",
   "crates/publet-net/src/server.rs": "189ed32321584a446d533b36e583239a3be2bdf86308c0f6dacebad53678a7d0",
   "crates/publet-net/src/sync.rs": "1e3e8bd414a6fe2cadacfeedb3a7e5312084509dc1a751ef55de231788ff17f2",
   "crates/publet-net/src/wire.rs": "f5a657b7070673308c42ab32b85207ec8bc3ff5a0d82a3b394e19450c86e2420"
  }
 },
 "package": "publet-net",
 "rules": {
  "1.1": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "carried",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "carried",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "carried",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "carried",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "carried",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "judged_in": "0.6.2",
   "parts": {
    "crate-docs:related": "a4988e965584dcdcff602079821ebab6f565b29e606f9819dd6e3fc650b2585b",
    "lock:related": "b947220cc342091a6870316779e623e85737a8df93eb1bf0051f872fe3c38963"
   },
   "status": "carried",
   "text": "6e21809d892ae930004162bffd5b41a070da1aaff53453a00410f79b8b56cbae"
  },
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
    "tests": "8e0f73f987e4ce829db024056bcad66613c2defa627d0595678ad33b28c46409"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "aca5132db5c7e08c37ed37f1415b3c91ecd734faa2359884f522254b3760dcac"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "aca5132db5c7e08c37ed37f1415b3c91ecd734faa2359884f522254b3760dcac",
    "tests": "8e0f73f987e4ce829db024056bcad66613c2defa627d0595678ad33b28c46409"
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
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d",
    "readme": "8adeaf0e03d5b28f3410338b57626aca81082ae28dc1265064c8e2337f2c7a77"
   },
   "status": "carried",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "604cc7ae0fea107d0a293b58071443fae3fb34c7c7639009825b1641592a9ad5",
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
