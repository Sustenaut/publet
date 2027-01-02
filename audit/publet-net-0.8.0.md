---
package: publet-net
version: 0.8.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a01c11f435e1e8ec8b36ca5948b750e30ecaac0b
last-release: publet-net-v0.7.0
---

# Quality audit: publet-net 0.8.0

Prepared by `pubrules audit prepare` at `a01c11f` plus uncommitted changes, against the Rust crate standard named above. publet-net is a library. 0.8.0 is the version to release (`pubrel next --package publet-net`), after `publet-net-v0.7.0`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 18 rules that need judgement were then judged by Claude for what changed since 0.7.0 (`git diff publet-net-v0.7.0..HEAD -- crates/publet-net`), reading `src/client.rs`, `src/proof.rs`, and the changes to `src/sync.rs`, `src/server.rs`, the crate docs and the tests.

Sustenaut/publet#240 made what this release changes. `Client` has `Limits`: how long it waits, and how much it takes in one answer. The route for a proof answers with the path of a Merkle proof, and `Client::proof` checks it against a membership root. `declare` lets a replica serve what it took in. `sync` reads the domain's records and not the whole store. `ClientError` and the answer of the proof route changed, so this is a breaking release.

## Blocks a release

None.

## Falls short of the standard

None.

## Worth considering

1. **A peer that sends slowly can hold a client for long** (`crates/publet-net/src/client.rs`). `Limits::read` starts again with each piece that arrives, so a peer that sends a little within each minute is not given up on. What it can send is bounded by the largest answer, and the time is not. A limit on the whole answer would bound it, and would refuse a large domain over a slow line.
2. **§2.7 `usize` for a length from a peer** (`crates/publet-net/src/wire.rs`). carried from 0.7.0: `WireError::FrameTooLarge::size` is a `usize`. The length is a `u32` in the stream, so no value is lost on a 32-bit machine. A `u32` would say so, and is a breaking change.
3. **§4.1 the checks of `sync` as a whole** (`crates/publet-net/src/sync.rs`). carried from 0.7.0: each parser they call is fuzzed. What puts the results together, `links_of`, `link_stands` and `account_for` among it, is tested by example, not fuzzed.
4. **The newest records can be left out** (`crates/publet-net/src/sync.rs`). carried from 0.7.0: a peer that sends a domain up to an older generation is believed, unless the caller names the generation it wants. Section 14.1.2 has witnesses for this, and `sync` consults none.

0.7.0's finding 1, that the `proof` route proves nothing to the client, is fixed: the route sends the path, and `Client::proof` checks it. So is finding 2, that a client waits and reads without limit: `Limits` has both, with defaults of a minute and 256 MiB.

## Judged rules

<!-- rule 1.1 review -->
### §1.1 One sentence on what the crate is for

Verdict: Met. The first sentence says it is retrieval for the Publet Protocol, with a client and a server, and `sync`, which copies a domain from a peer that need not be trusted. It did not change.

The standard, section 1. Crate documentation, in `lib.rs`: **One sentence on what the crate is for**, then a runnable example of its central use.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 1.2 review -->
### §1.2 Overview

Verdict: Met. The overview names each public item by what a reader wants to do. The new ones are there: `Client::proof`, `Limits`, and `declare` for a replica that is to be served.

The standard, section 1. Crate documentation, in `lib.rs`: **Overview:** the main types and functions, each linked, and the invariants they keep. A table works well for a crate of modules.

What the machine found:
- `crates/publet-net/src/lib.rs:79`: the Overview section
<!-- /rule -->

<!-- rule 1.3 review -->
### §1.3 A map of the rest of the page

Verdict: Met. The map names Examples, Why this crate?, Related crates, Crate features, Minimum Rust version and Versioning, which are all the sections that follow, and the longer documents.

The standard, section 1. Crate documentation, in `lib.rs`: **A map of the rest of the page**, with links to its sections.

What the machine found:
- `crates/publet-net/src/lib.rs:99`: 5 line(s) link to sections of the page before Examples: does the map cover the page?
<!-- /rule -->

<!-- rule 1.4 review -->
### §1.4 Examples

Verdict: Met. The opening example serves a domain and copies it. The one under Examples shows a peer that leaves something out, and that nothing is stored. Both run as doctests.

The standard, section 1. Crate documentation, in `lib.rs`: **Examples:** a cookbook of `## Example: <what it does>` blocks. They show edge cases and failures, not only the happy path: a rejected input, a boundary, a cycle, saturation.

What the machine found:
- `crates/publet-net/src/lib.rs:110`: the Examples section
<!-- /rule -->

<!-- rule 1.5 review -->
### §1.5 Why this crate?

Verdict: Met. The section says what a synchronizing reader discloses and that the peer is not trusted. Both still hold: `no_route_accepts_a_list_of_held_identifiers` checks the first, and `tests/tampering.rs` the second.

The standard, section 1. Crate documentation, in `lib.rs`: **Why this crate?** What it does that a general-purpose crate would get wrong for this use. Say why, concretely.

What the machine found:
- `crates/publet-net/src/lib.rs:149`: the Why this crate? section
<!-- /rule -->

<!-- rule 1.6 review -->
### §1.6 Related crates

Verdict: Met. The row for gix-protocol moved to 0.70.0, whose source was read: a fetch still sends the commits the client has. The row for iroh-blobs is as at 0.7.0, and 0.105.0 is still its newest release (Checks run). The section claims a reading and no run.

The standard, section 1. Crate documentation, in `lib.rs`: **Related crates:** a table of crates doing similar jobs. Give the version checked and why this crate takes another approach. Every claim rests on a check that was actually run: an input tried, a root compared. A crate adopted rather than reimplemented is named too, as something this one builds on.

What the machine found:
- `crates/publet-net/src/lib.rs:165`: the Related crates section
- `crates/publet-net/src/lib.rs:172`: `iroh-blobs` 0.105.0; not a dependency; crates.io: 0.105.0: is the claim checked by a run?
- `crates/publet-net/src/lib.rs:173`: `gix-protocol` 0.70.0; not a dependency; crates.io: 0.70.0: is the claim checked by a run?
<!-- /rule -->

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met. `Client::proof` hides the same 39 lines as the other examples, `publish` and `serve`, and a visible comment says that the crate's own example shows them. `Client::with_limits` hides one line that uses the result, and `declare` hides its temporary directory.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- changed since 0.7.0, so to judge again: `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met. No example changed: `sync`'s is the one the machine lists in `src/sync.rs`, at a new line. 0.6.2's verdict stands. The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from. What the machine found: - changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs` - for every other file, 0.6.2's verdict stands: Verdict: Met. Seven examples hide the same 39 lines, `publish` and `serve`, and each says in a visible comment t...
- `crates/publet-net/src/client.rs:156`: `Client::new`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:231`: `Client::with_proxy`'s example hides 1 setup line(s), from `# let _ = client;`
- `crates/publet-net/src/client.rs:259`: `Client::with_limits`'s example hides 1 setup line(s), from `# let _ = client;`
- `crates/publet-net/src/client.rs:333`: `Client::object`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:421`: `Client::declared_set`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:504`: `Client::pack`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:588`: `Client::delta`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:686`: `Client::proof`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:794`: `Client::checkpoints`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/client.rs:880`: `Client::offer`'s example hides 9 setup line(s), from `# /// Serves a store on a free port, and returns its address.`
- `crates/publet-net/src/server.rs:47`: `Node::new`'s example hides 2 setup line(s), from `# let dir = tempfile::tempdir()?;`
- `crates/publet-net/src/server.rs:127`: `router`'s example hides 3 setup line(s), from `# async fn main() -> Result<(), Box<dyn std::error::Error>> {`
- `crates/publet-net/src/sync.rs:160`: `sync`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
- `crates/publet-net/src/sync.rs:317`: `declare`'s example hides 1 setup line(s), from `# let dir = tempfile::tempdir()?;`
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met, after a change to the docs. Reading it found that no method's section named the limit on an answer. Each now names `ClientError::TooLarge` and the limit it comes from, and `sync` says that a peer may send more than the limits allow. Each was compared with the code. `proof` names `Unproven` and `NoProof`. `sync` said that nothing was stored when what arrived is not the domain. It now says so for every failure but the store's own, which is what the code does: every check comes before the first `put`.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

What the machine found:
- changed since 0.7.0, so to judge again: `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met. No public function's errors changed. A key link that does not stand links nothing, so a record its key signed is refused by `check_records` as `Refusal::Signature`. A link that arrived and accounts for nothing is `Refusal::NotInDomain`. Both are what arrived not being the domain, as `sync`'s section says, and both come before the first `put`. The new code in `server.rs` is in a private function, whose store errors are a 500 like the rest. The rest is 0.6.2's verdict. The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a pr...
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. Nothing can panic, so there is no section. `cargo clippy` passes under the workspace's denials of `unwrap`, `expect`, `panic` and indexing. The arithmetic on what a peer sends was read: the room left in an answer is a limit less the bytes already held, which never exceed it.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

What the machine found:
- changed since 0.7.0, so to judge again: `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met. The new code has no indexing, `unwrap` or arithmetic. It compares, counts with `len`, and skips what does not parse. `cargo clippy -p publet-net --all-targets` passes under the workspace's denials. The rest is 0.6.2's verdict. The standard, section 2. Item documentation: **`# Panics`** wherever something can panic. What the machine found: - changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs` - for every other file, 0.6.2's verdict stands: Verdict: Met. Nothing can panic, so there is no section. The workspace denies `unwrap_us...
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met. `sync`'s `# Complexity` was rewritten with the code: it reads the domain's records, and the whole store only when the generation table has no genesis of the domain. The new functions make one request, or one pass over the domain's records. Nothing depends on the platform.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

What the machine found:
- changed since 0.7.0, so to judge again: `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met, after a change to the docs. `sync`'s `# Complexity` did not name the new step over key links, It now does: the step indexes what arrived once, after a change this audit made, so it grows with what the peer sent. Nothing depends on the platform. The rest is 0.6.2's verdict. The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ. What the machine found: - changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs` - for ev...
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. The numbers in a proof are `u64`. The sizes in `Limits` are `usize`. They are the caller's own, and bound what this machine holds in memory. `WireError::FrameTooLarge::size` is as at 0.7.0 (finding 2).

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- changed since 0.7.0, so to judge again: `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met. The change adds no size, index or length: a `Link` holds two identifiers as text. The rest is 0.6.2's verdict. The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory. What the machine found: - changed since 0.6.2, so to judge again: `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs` - fo...
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable, as at 0.7.0. The crate has no `testdata/` and claims no independent source. The routes and the stream are defined only by the publet specification.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met. `tests/wire.rs` has three properties over random streams. `src/proof.rs` tests every member, and every absent name, of each small membership, which is exhaustive at those sizes.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable, as at 0.7.0. No established crate implements this interface. The scenarios are the outside check, and now recompute the root from a proof in Python.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest, tempfile, tokio
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. The claims that are new or changed in `tests/limits.rs`, `tests/sync.rs` and `tests/tampering.rs` were read. Each test calls what its comment names, and asserts on the result or the error.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.7.0, so to judge again: `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met. The three new claims in `tests/linked.rs`, `router, sync`, were read: each test serves a store with `router` and calls `sync`, and asserts what was stored or that it was refused. Of the claims added to the asynchronous tests, `Client::object, ClientError` on `other_bytes_than_those_asked_for_are_refused` and `sync, SyncError, Refusal` on `whatever_is_left_out_is_noticed` were read, and each test calls and matches what it names. 0.6.2's finding 4 is fixed. The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: mod...
- `crates/publet-net/src/wire.rs:97`: // covers: wire::pack, wire::unpack, WireError
- `crates/publet-net/tests/limits.rs:45`: // covers: Client::with_limits, Limits, ClientError
- `crates/publet-net/tests/limits.rs:61`: // covers: Client::with_limits, Limits, ClientError
- `crates/publet-net/tests/limits.rs:80`: // covers: Client::with_limits, Limits
- `crates/publet-net/tests/linked.rs:174`: // covers: router, sync
- 31 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Met. The README links the docs, and has Usage, one example, the minimum Rust version and Security. Its Usage line now says `publet-net = "0.8"`. Its example differs from the crate docs' and uses nothing that changed.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `crates/publet-net/README.md`: sections publet-net | Documentation | Usage | Example | Minimum Rust version | Security
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. `SECURITY.md` gives the private reporting route and a row for publet-net, says which check runs when, and lists the five bugs fuzzing found. What changed since 0.7.0 is the supported version, now 0.8.x, and the fuzzing paragraph, which names a peer's proof that an object is in a domain. No workflow changed, and release.json did not.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `crates/publet-net/SECURITY.md:36`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:41`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:45`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:48`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:48`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:48`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:75`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:76`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:82`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:84`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-net/SECURITY.md:86`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met. The sentences are plain, and each states one thing. One in `sync`'s `# Complexity` joined two with a semicolon, and was split for this audit. The one left at `src/sync.rs:17` ends an entry of a list. Nothing planned is written as done.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.7.0, so to judge again: `SECURITY.md`, `crates/publet-net/README.md`, `crates/publet-net/SECURITY.md`, `crates/publet-net/src/client.rs`, `crates/publet-net/src/lib.rs`, `crates/publet-net/src/proof.rs`, `crates/publet-net/src/server.rs`, `crates/publet-net/src/sync.rs`
- for every other file, 0.7.0's verdict stands: Verdict: Met. The new docs, all on private items, are plain and name the section they follow. So are the sentences added to `sync`'s `# Complexity`. The semicolon the machine found still ends an entry of a list in `sync`'s module docs. The rest is 0.6.2's verdict. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that ...
- `crates/publet-net/src/sync.rs:17`: two ideas joined by a semicolon
<!-- /rule -->

## Carried from 0.7.0

None: every rule left for review changed, or what it depends on did.

## Sections met

- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, MSRV:** the section states 1.98 and the policy.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§4, fuzzing:** every parse-like entry point is reached by a fuzz target, or was judged at the last release.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 24 items, 16 functions, 329 hidden setup line(s) |
| `cargo doc -p publet-net --no-deps` | pass |
| `cargo clippy -p publet-net --all-targets` | pass |
| `cargo test --doc -p publet-net` | pass (20 doctests) |
| crates.io: the newest release of each Related crates row | 2 asked: 0 newer |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-net` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p publet-net` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo test -p publet-net` | pass (33 tests, 20 doctests) |
| `cargo +nightly fuzz run membership_proof`, 41 s | 444,081 runs, no crash |
| `pytest steps/test_net.py steps/test_command_line.py` in `tests/`, on the built programs, before the last change to docs | pass (160 tests) |
| `cargo publish --dry-run --locked --allow-dirty -p publet-net -p pub-serve -p pub-sync -p publet-cli` (before the versions are raised) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "a01c11f435e1e8ec8b36ca5948b750e30ecaac0b",
 "files": {
  "each:docs": {
   "SECURITY.md": "5767857d3797a44598f7d89600db7c72ffa975b4b99b8f83e3402dae7a36ab3f",
   "crates/publet-net/README.md": "821f64eaf05bd2fdf6cc5f43f46ab0ec877605bd3c7b6254f8578fb92918b4ff",
   "crates/publet-net/SECURITY.md": "5767857d3797a44598f7d89600db7c72ffa975b4b99b8f83e3402dae7a36ab3f"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-net/src/client.rs": "5438725e571c119a015faa966dd1a8c0f838576fb19c717fde6c7877d56757ce",
   "crates/publet-net/src/lib.rs": "fa8f49fba1f48833f6f765de00942e6e4183d965b20908c273d1d33367f0bf14",
   "crates/publet-net/src/proof.rs": "5ac5f3db958279665400582e2fdbfd16e0d88257eda52627a92cede3e685e381",
   "crates/publet-net/src/server.rs": "adc504d7677f8a62f76ff6e2d0fa05303f795396d54d0f5ee3888f6cbff7df00",
   "crates/publet-net/src/sync.rs": "88dc626928ee52e75b2fc7cbdbfdbbcd91f2f8aeed3c00bc48814cc077a685c7",
   "crates/publet-net/src/wire.rs": "f5a657b7070673308c42ab32b85207ec8bc3ff5a0d82a3b394e19450c86e2420"
  }
 },
 "package": "publet-net",
 "rules": {
  "1.1": {
   "parts": {
    "crate-docs": "7116871bd46f2b1ada0238f77dcacfe8308915dbe2d6834dbb1784579dce0b3c"
   },
   "status": "judged",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "parts": {
    "crate-docs": "7116871bd46f2b1ada0238f77dcacfe8308915dbe2d6834dbb1784579dce0b3c"
   },
   "status": "judged",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "parts": {
    "crate-docs": "7116871bd46f2b1ada0238f77dcacfe8308915dbe2d6834dbb1784579dce0b3c"
   },
   "status": "judged",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "parts": {
    "crate-docs": "7116871bd46f2b1ada0238f77dcacfe8308915dbe2d6834dbb1784579dce0b3c"
   },
   "status": "judged",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "parts": {
    "crate-docs": "7116871bd46f2b1ada0238f77dcacfe8308915dbe2d6834dbb1784579dce0b3c"
   },
   "status": "judged",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "parts": {
    "crate-docs:related": "1fe458ec0acce91575e1d84132bc51fc533241f3f7f0f31c504a810dea1362ae",
    "lock:related": "c3a1f806bdf1639062a8aec7ba0787f40be999d1df2bf352114c6d17e8aa5b8b"
   },
   "status": "judged",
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
    "tests": "135ce32259d1b889ab5749ce9ae0e307b86f95c15d866768ebd40ddbaba90599"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "5c6c0e938ab1a02b9bf8c3e3f8fbdc4051b743caefb7f0ab6b082a40a97794d5"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "5c6c0e938ab1a02b9bf8c3e3f8fbdc4051b743caefb7f0ab6b082a40a97794d5",
    "tests": "135ce32259d1b889ab5749ce9ae0e307b86f95c15d866768ebd40ddbaba90599"
   },
   "status": "judged",
   "text": "0d68534cd0642375f3ec136c4474fc1c8af2b375092a2dd13d200467a9568be2"
  },
  "3.4": {
   "parts": {},
   "status": "judged",
   "text": "71376b49ec2616e319b7a929ceaf1c94549cc55ab180bbf275f33732a9303b4a"
  },
  "5.5": {
   "parts": {
    "crate-docs": "7116871bd46f2b1ada0238f77dcacfe8308915dbe2d6834dbb1784579dce0b3c",
    "readme": "821f64eaf05bd2fdf6cc5f43f46ab0ec877605bd3c7b6254f8578fb92918b4ff"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "bd00e34f9842372a17e8afc5ff85bc0381969859f7b2bb60ac18e570256012b6",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "36c1393450ce55ca766b799bb82852615ea7d10f2c7957d762377a02ef9a0319",
    "workflows": "0ce5f05591d5f3dc69fd230eb7e5d45658b3b729d43e34372dc48d28dbb8be9a"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
