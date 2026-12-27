---
package: publet-net
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-27
auditor: pubrules audit prepare (pubrules 0.75.2), judged by Claude
commit: 0e041fe92806ecae09ea7a6f8ede428515f02548
last-release: none
---

# Quality audit: publet-net 0.6.2

Prepared by `pubrules audit prepare` at `0e041fe` plus uncommitted changes, against the Rust crate standard named above. publet-net is a library. 0.6.2 is the version to release (`pubrel next --package publet-net`), after no earlier release.

The header says "last-release: none", but crates.io has publet-net 0.6.1, released with the rest of the publet family. 0.6.2 is its first release under its own version.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 20 rules that need judgement were then judged by Claude, reading the whole of the crate's `src/`, `tests/`, README and `TESTING.md`, `SECURITY.md` and `fuzz/fuzz_targets/wire_unpack.rs`.

What this release adds is `sync`, which copies a domain from a peer and stores nothing unless it is whole, and the documentation, tests and fuzzing that the other published crates have.

Reading it for this audit, and the review of the audit, found five faults, which Sustenaut/publet#216 fixed. The server answered whether an object is in a domain from the manifest's set, so an object added later was "absent" and one removed later "present". It wrote a malformed member into the JSON of that answer as it came, where its documentation promises a 400. The crate's page, and `sync`'s module, said that the publisher signed what a client takes in, though records that nobody signed are taken in with a warning. A first copy took whichever key signed first for the publisher, so a peer could sign the whole history with its own key. And a node did not send the rotations of a key, so a client refused a domain whose publisher had rotated its key.

That pull request still took in unsigned records, and another key after them, with a warning. The one with this report closes that: a record that the domain's manifest does not cover needs the signature of the manifest's author, or of a key that continues it, on itself or on a later record.

## Blocks a release

None. The two findings of the prepare, §5.4 and RS-PKG-01, are that publet-domain 0.6.2 is not on crates.io yet: see Sections met.

## Falls short of the standard

None.

## Worth considering

1. **The `proof` route proves nothing to the client** (`crates/publet-net/src/server.rs`). Section 14.4 of the specification has it return an inclusion or absence proof. It returns the server's own finding and the root, without the path, so a client cannot check it. No client here calls it.
2. **A client waits and reads without limit** (`crates/publet-net/src/client.rs`). `Client` sets no timeout and no largest response, so a peer can hold a synchronization open, or fill the memory of the process. It cannot make a replica store anything wrong.
3. **§2.7 `usize` for a length from a peer** (`crates/publet-net/src/wire.rs`). `WireError::FrameTooLarge::size` is a `usize`. The length is a `u32` in the stream, so no value is lost on a 32-bit machine. A `u32` would say so, and is a breaking change.
4. **§3.4 `// covers:` comments** (`crates/publet-net/tests/sync.rs`, `tests/tampering.rs`). The asynchronous tests have none, because the pinned pubrules does not count asynchronous functions. Sustenaut/pubrules#474 fixes that, and the comments follow when publet moves to it.
5. **§4.1 the checks of `sync` as a whole** (`crates/publet-net/src/sync.rs`). Each parser they call is fuzzed. What puts the results together is tested by example, not fuzzed.
6. **The newest records can be left out** (`crates/publet-net/src/sync.rs`). A peer that sends a domain up to an older generation is believed, unless the caller names the generation it wants. Section 14.1.2 has witnesses for this, and `sync` consults none.

## Judged rules

<!-- rule 1.1 review -->
### §1.1 One sentence on what the crate is for

Verdict: Met. The first paragraph says what the crate is: an HTTP client and server for signed, content-addressed objects, and `sync`. The example serves a domain from one store and copies it to another, which is the crate's central use, and it runs.

The standard, section 1. Crate documentation, in `lib.rs`: **One sentence on what the crate is for**, then a runnable example of its central use.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 1.2 review -->
### §1.2 Overview

Verdict: Met. `sync`, `Client`, `Node`, `router` and `wire` are each linked, with what they check and what they leave to `sync`. The invariant of `sync` is stated, with which records need the publisher's signature and what it does about unsigned ones.

The standard, section 1. Crate documentation, in `lib.rs`: **Overview:** the main types and functions, each linked, and the invariants they keep. A table works well for a crate of modules.

What the machine found:
- `crates/publet-net/src/lib.rs:79`: the Overview section
<!-- /rule -->

<!-- rule 1.3 review -->
### §1.3 A map of the rest of the page

Verdict: Met. The list links Examples, Why this crate?, Related crates, Crate features, Minimum Rust version and Versioning, which are all the sections after the Overview, and the three longer documents.

The standard, section 1. Crate documentation, in `lib.rs`: **A map of the rest of the page**, with links to its sections.

What the machine found:
- `crates/publet-net/src/lib.rs:96`: 5 line(s) link to sections of the page before Examples: does the map cover the page?
<!-- /rule -->

<!-- rule 1.4 review -->
### §1.4 Examples

Verdict: Met. The crate page shows a peer that leaves something out, and that the replica then stores nothing. The items' examples show other failures: an object the peer does not hold, a generation it has no record of, an address that is no proxy, a stream one byte short, an offer made twice, and a generation the peer has not reached.

The standard, section 1. Crate documentation, in `lib.rs`: **Examples:** a cookbook of `## Example: <what it does>` blocks. They show edge cases and failures, not only the happy path: a rejected input, a boundary, a cycle, saturation.

What the machine found:
- `crates/publet-net/src/lib.rs:107`: the Examples section
<!-- /rule -->

<!-- rule 1.5 review -->
### §1.5 Why this crate?

Verdict: Met. It says what a list of held objects discloses, and what the peer learns here instead: the domain followed and how far behind the reader was. The routes match: the only one with a body takes one object. The last paragraph is `sync`'s check, and `tests/tampering.rs` tests each part of it.

The standard, section 1. Crate documentation, in `lib.rs`: **Why this crate?** What it does that a general-purpose crate would get wrong for this use. Say why, concretely.

What the machine found:
- `crates/publet-net/src/lib.rs:146`: the Why this crate? section
<!-- /rule -->

<!-- rule 1.6 review -->
### §1.6 Related crates

Verdict: Met. The claims are about how each crate is made, so reading is the check, and the text says so. In iroh-blobs 0.105.0, `Hash` wraps `blake3::Hash`. In gix-protocol 0.69.0, `fetch::Arguments::have` adds a commit to the list that the request sends. The four crates it builds on are named.

The standard, section 1. Crate documentation, in `lib.rs`: **Related crates:** a table of crates doing similar jobs. Give the version checked and why this crate takes another approach. Every claim rests on a check that was actually run: an input tried, a root compared. A crate adopted rather than reimplemented is named too, as something this one builds on.

What the machine found:
- `crates/publet-net/src/lib.rs:162`: the Related crates section
- `crates/publet-net/src/lib.rs:169`: `iroh-blobs` 0.105.0; not a dependency; crates.io: 0.105.0: is the claim checked by a run?
- `crates/publet-net/src/lib.rs:170`: `gix-protocol` 0.69.0; not a dependency; crates.io: 0.69.0: is the claim checked by a run?
<!-- /rule -->

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met. Seven examples hide the same 39 lines, `publish` and `serve`, and each says in a visible comment that they are in the crate's own example, where they are shown in full. What the others hide is a temporary directory, a store and the runtime.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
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
- `crates/publet-net/src/sync.rs:143`: `sync`'s example hides 39 setup line(s), from `# /// Stores a domain with one claim, and returns its name and the cla`
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met. Every function that returns a `Result` has the section, and each was compared with the code. `object` and `unpack` name the conditions. `offer` says which statuses are not errors. `sync` says that a refusal leaves the store as it was, and that is so: every check comes before the first `put`. The reasons are the variants of `Refusal`, each documented.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. Nothing can panic, so there is no section. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and clippy passes. The arithmetic on what a peer or a client sends was read. `latest` adds with `saturating_add`, `delta` adds to a number below another, and `unpack` adds lengths that it has compared with the largest object.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met. `sync` states its cost: it reads the whole store, and computes a root for each record from the genesis. Issue #208 is about the first. The other functions make one request, or one pass over their input. Nothing depends on the platform.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met. Generations are `u64` in `Client`, in the routes and in `Synced`. `Synced::stored` and `Synced::members` count what is in memory. `WireError::FrameTooLarge::size` holds a `u32` from the stream, and no value of it depends on the target (see Worth considering).

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as not applicable. The crate has no `testdata/` and claims no independent source. The routes and the stream are defined only by the publet specification.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met. `tests/wire.rs` has three properties over random streams: what was packed is unpacked, a stream has one reading, and one cut inside a frame is refused. The history that `sync` replays has its properties in publet-domain.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as not applicable. No established crate implements this interface. The scenarios are the outside check of the stream: they read and write it in Python.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest, tempfile, tokio
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. All seven claims were read against their tests, and each test calls what it names, except that the claim on `router` is met by reading its table of routes. The asynchronous tests have no comment (see Worth considering).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- `crates/publet-net/src/wire.rs:97`: // covers: wire::pack, wire::unpack, WireError
- `crates/publet-net/tests/sync.rs:219`: // covers: router
- `crates/publet-net/tests/sync.rs:299`: // covers: wire::pack, wire::unpack
- `crates/publet-net/tests/sync.rs:307`: // covers: wire::unpack
- `crates/publet-net/tests/wire.rs:12`: // covers: wire::pack, wire::unpack
- 7 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. `wire_unpack` reads a stream and asserts that an accepted one packs to the same bytes. What the stream holds goes to `Object::parse`, `Generation::from_object`, `Manifest::from_object`, `replay`, `check_records` and `check_publisher`, which `object_parse` and `domain_records` fuzz. Checkpoints and the declared set are lines, and one that is not a number is passed over. The server reads identifiers with `Cid`, which `cid_parse` fuzzes, and integers. The checks that join these are in private functions (see Worth considering).

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.4 review -->
### §5.4 Docs build as docs.rs builds them

Verdict: Met. `cargo package` alone fails until publet-domain 0.6.2 is on crates.io. The package that the joint dry run made was built on nightly with docs.rs's flags, against the package of publet-domain, and gave no warning (Checks run).

The standard, section 5. Packaging and metadata: **Docs build as docs.rs builds them.** That means from the packaged crate, on nightly, with `--cfg docsrs` and the metadata's flags, with no warnings.

To judge: run it before each release

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Met. It has the Documentation link with what the docs cover, Usage with the crates a caller needs, one example that is not on the crate page, the minimum Rust version, and Security. It said that a peer learns nothing about what the reader holds. It now says that the peer learns the generation.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `crates/publet-net/README.md`: sections publet-net | Documentation | Usage | Example | Minimum Rust version | Security
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. It gives the private reporting route and a row for publet-net, says which check runs when, and lists the five bugs fuzzing found. Its fuzzing paragraph names the stream of objects that a peer sends.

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

Verdict: Met. The sentences are plain, and each states one thing. The semicolon the machine found ends an entry of a list in `sync`'s module docs. Nothing planned is written as done.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- `crates/publet-net/src/sync.rs:17`: two ideas joined by a semicolon
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-domain 0.6.2 is on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-net` failing, because crates.io has publet-domain only up to 0.6.1 and this crate calls `replay` and `check_publisher`, which 0.6.2 adds. Packaged together, as in `cargo publish --dry-run --locked -p publet-domain -p publet-net`, both build, publet-net against the package of publet-domain and not against the workspace. The release cuts publet-domain first. Publish it before publet-net.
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
| docs.rs build | packaging fails |
| `cargo publish --dry-run --locked -p publet-net` (with --allow-dirty: the tree has uncommitted changes) | fails |
| `cargo +1.98 check --locked -p publet-net` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
| `cargo publish --dry-run --locked -p publet-domain -p publet-net -p pub-serve -p pub-sync -p publet-cli` (with --allow-dirty; before the versions of the programs are raised) | pass |
| `cargo publish --dry-run --locked -p publet-domain -p publet-net` (with --allow-dirty) | pass |
| `cargo +nightly doc --no-deps --all-features` in the packaged crate, with `--cfg docsrs -D warnings --generate-link-to-definition` and the packaged publet-domain | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "0e041fe92806ecae09ea7a6f8ede428515f02548",
 "files": {
  "each:docs": {
   "SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319",
   "crates/publet-net/README.md": "364de084d7d76b4e72e964dfed0be140940abba494e1fe9e889d7fd74bf2a054",
   "crates/publet-net/SECURITY.md": "f279524830cb50eece7b4c65c9da551f55f5b97a804137013bb22a29b8bbf319"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-net/src/client.rs": "a9d7b22a9fdc0720f3884e1193f0cef02092fe901cb08499fd1e894ea8ff90dc",
   "crates/publet-net/src/lib.rs": "70f7fb6a0b00474816cc53f0b6b7a39da6c373ce4f1d86826c1371a483e82a9f",
   "crates/publet-net/src/server.rs": "1f78dffdccbf5205a49739d626be788b41922a2e6e97d62d57b66e0229d2d16c",
   "crates/publet-net/src/sync.rs": "a0e1abb12dcec74a77b870f13938b2894163751e9bed0cadc1998b74803f9fe5",
   "crates/publet-net/src/wire.rs": "f5a657b7070673308c42ab32b85207ec8bc3ff5a0d82a3b394e19450c86e2420"
  }
 },
 "package": "publet-net",
 "rules": {
  "1.1": {
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "judged",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "judged",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "judged",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "judged",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d"
   },
   "status": "judged",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "parts": {
    "crate-docs:related": "a4988e965584dcdcff602079821ebab6f565b29e606f9819dd6e3fc650b2585b",
    "lock:related": "b947220cc342091a6870316779e623e85737a8df93eb1bf0051f872fe3c38963"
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
    "tests": "00e513c38e982ed2d4fef6f05bfd312c8914599fd4722309b1aaafd215e70c03"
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
    "tests": "00e513c38e982ed2d4fef6f05bfd312c8914599fd4722309b1aaafd215e70c03"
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
  "5.4": {
   "parts": {
    "manifest:features": "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
    "manifest:metadata": "3d8f104716c7dd5487aee55ca383ee3eb57024f0b02c3036a9f5bdfb70069c50"
   },
   "status": "judged",
   "text": "7d88446a23fac70160ad8d86690f8a4f33a2abc08cadc877b04f5d31fdaf7540"
  },
  "5.5": {
   "parts": {
    "crate-docs": "924619321ab7c14d12169a9f659d675828f644a4a544a7218a1ed306b27aaf3d",
    "readme": "364de084d7d76b4e72e964dfed0be140940abba494e1fe9e889d7fd74bf2a054"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "cc2fa4fd95d7b0e76d4d8a4ed06882038000bba77488035d8893904b7705c542",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c075d476f6099ac5db45f467aef73c3c8adf2e6a67b755b57ec72ef1fb0cbb05",
    "workflows": "8457369b18ddb645313fcae4864a8e47cc7a0babe5c8e0b1285a649c4fd5158b"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
