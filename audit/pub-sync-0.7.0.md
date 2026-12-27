---
package: pub-sync
version: 0.7.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-27
auditor: pubrules audit prepare (pubrules 0.75.2), judged by Claude
commit: 0e041fe92806ecae09ea7a6f8ede428515f02548
last-release: pub-sync-v0.6.2
---

# Quality audit: pub-sync 0.7.0

Prepared by `pubrules audit prepare` at `0e041fe` plus uncommitted changes, against the Rust crate standard named above. pub-sync is a command-line tool (binary only): section 9 applies. 0.7.0 is the version to release (`pubrel next --package pub-sync`), after `pub-sync-v0.6.2`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 14 rules that need judgement were then judged by Claude for what changed since 0.6.2, reading the whole of `bin/pub-sync/src/main.rs`, and one verdict is carried.

0.7.0 checks what a peer sends against the domain asked for, through `publet_net::sync`, and stores nothing unless it is the whole domain. 0.6.2 stored whatever arrived with acceptable signatures. `--from` is gone, since the replica says which generation it holds.

Reading it for this audit found that no row said the printed line had changed: it gained `members`, and its `from` can be null. Sustenaut/publet#216 records that as `changed`. It also corrects the texts that said the publisher signed every record taken in. The review of the audit found that a first copy took whichever key signed first for the publisher. The pull request with this report settles whose signature is needed: a record that the domain's manifest does not cover is refused unless the author of the manifest, or a key that continues it, signed it or a later one.

## Blocks a release

None. The finding of the prepare, RS-PKG-01, is that publet-net 0.6.2 is not on crates.io yet: see Sections met.

## Falls short of the standard

1. **§9.1 README** (`README.md`). carried from 0.6.2: the README has no why this tool section.
2. **§9.1 README** (`README.md`). carried from 0.6.2: the README has no related tools section.
3. **§9.1 README** (`README.md`). carried from 0.6.2: the README has no installation section.
4. **§9.1 README** (`README.md`). carried from 0.6.2: the README has no Minimum Rust version section.
5. **§10.1 Writing** (`README.md`). carried from 0.6.2: README paragraphs join two ideas with a semicolon (the lines under §10.1 below).

0.6.2's finding 5, that `publet_net::wire::unpack` had no fuzz target, is fixed by `wire_unpack` (Sustenaut/publet#211).

## Worth considering

6. **§3.2 property tests** (`bin/pub-sync/Cargo.toml`). proptest is not a dev-dependency.
7. **A peer can leave out the newest records.** The program then says it reached an older generation. `--to` refuses that when the caller knows which one to expect.
8. **A peer can keep the program waiting.** The client it uses has no timeout and no largest response, as the audit of publet-net 0.6.2 says.

## Judged rules

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.6.2. The program has no vectors of its own. The workspace's `vectors/` are checked by `make vectors-check`, which passes (Checks run).

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, as at 0.6.2 (finding 6): the program has no property tests of its own. It is thinner than it was, because the checks moved to publet-net and publet-domain, whose properties cover the stream and the history.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-sync/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Worth considering (the §3.2 finding above): the program has no property tests of its own. It is a thin command line over `publet-core`, `publet-store`, `publet-domain`, `publet-net`, and `publet-core` has property tests for the logic it calls. The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Not applicable, as at 0.6.2: no established tool implements this program. The Gherkin suite is the outside check. It drives the binary only through `PUBLET_BIN_DIR`, against a peer whose answers it changes in Python.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Nothing to judge, as at 0.6.2: the program has no Rust tests. Its tests are the Gherkin scenarios (§9.4).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-sync/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Nothing to judge: the program has no Rust tests. Its tests are the Gherkin scenarios (§9.4). The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area. To judge: is the claim true? What the machine found: - 0 `// covers:` comments in all; spot-check that each test exercises what it claims
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. What a peer sends is read by `publet_net::wire::unpack`, which `wire_unpack` now fuzzes, and then by the readers that `object_parse` and `domain_records` fuzz. The program itself parses an identifier, fuzzed by `cid_parse`, and an integer.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Not applicable as written: a program has no crate docs for its README to differ from. Its documentation is the repository README and its `--help`, judged under §9.1 and §9.5.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. `SECURITY.md` says how to report privately, which check runs when, and which bugs fuzzing found. What changed since 0.6.2 is its rows for publet-domain and publet-net, and the fuzzing paragraph, which now names the generation records and the stream that a peer sends. The one reader it lists without a target is publet-graph's `Attested::read`.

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

Verdict: Falls short, as at 0.6.2 (findings 1 to 4). The README's section Serving and syncing shows the command, says what its requests carry, what it refuses, and what it takes in with a warning. It agrees with `--help`, which no longer has `--from`.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Met. The module docs say what the program asks for, what it checks before it stores, which records need a signature, and that an unsigned one it takes in is a warning. No private item is undocumented (Checks run).

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-sync/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Met. The module docs say what the program does and why, and every private item is documented (the `PROGRAM` constant got its doc comment for this audit). The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_priv...
<!-- /rule -->

<!-- rule 9.3 review -->
### §9.3 Its versioned interface is what users depend on

Verdict: Met. Its versioned interface is its command line, the line it prints and its exit codes. `--from` gone, and `members` and a null `from` in the line, are `changed` rows. What it refuses that it took before are `fixed` rows. The exit codes are the same: 69 when the peer cannot be asked, and 1 when what it sent is refused.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Met. 30 scenarios run the built `pub-sync`, 26 of them outside `command_line.feature` (from `coverage/links.json`, which `make rules` records). They cover a whole domain, a replica far behind, one without its genesis, seven ways to send something else, a generation not reached, another history, signed and forged records, unsigned ones that the manifest or a later signature covers and ones that nothing does, a history signed by another key, a rotated key, a rotation the publisher did not sign, and what a request discloses.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-sync/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Met. Traced by running all 750 scenarios through wrappers that log each program run: 8 scenarios run `pub-sync`, 4 of them outside `command_line.feature` (net). The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests. What the machine found: - tests/features has 3 feature files
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met. `--help` exits 0 and prints 24 lines on stdout: the summary, an example, usage, options and exit codes. What changed since 0.6.2 is that `--from` is gone.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub-sync --help` exits 0 and prints 24 lines to stdout, nothing to stderr
- no USAGE or HELP string constant in the sources, so the usage text was not compared with the last release: read `--help`
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Nothing to judge, as at 0.6.2: no Rust tests in the program.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.6.2, so to judge again: `bin/pub-sync/src/main.rs`, `tests/features/command_line.feature`
- for every other file, 0.6.2's verdict stands: Verdict: Nothing to judge: no Rust tests in the program. The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary. The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, as at 0.6.2 (finding 5): README paragraphs join two ideas with a semicolon, on the lines the machine lists. The program's own text is plain, one idea per sentence. So are the new sentences of the README's section Serving and syncing.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.6.2, so to judge again: `README.md`, `SECURITY.md`, `bin/pub-sync/src/main.rs`
- for every other file, 0.6.2's verdict stands: Verdict: Falls short (finding added above), as at publet-cli 0.6.1: README paragraphs join two ideas with a semicolon (the lines the machine lists). The program's own text (module docs and its help in `PROGRAM`) is plain, one idea per sentence. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done. ...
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
- and 4 more
<!-- /rule -->

## Carried from 0.6.2

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.6.2)

Verdict: Nothing to judge: the README names no related tools (the §9.1 finding above).

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.2.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-domain and publet-net 0.6.2 are on crates.io.** The prepare for this version found `cargo publish --dry-run -p pub-sync` failing, because crates.io has publet-domain and publet-net only up to 0.6.1 and the workspace asks for 0.6.2. Packaged together, as in `cargo publish --dry-run --locked -p publet-domain -p publet-net -p pub-serve -p pub-sync -p publet-cli`, all five build, each against the packages of the others and not against the workspace. The release cuts them together. Publish them in that order.
- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pub-sync --no-deps` | pass |
| `cargo clippy -p pub-sync --all-targets` | pass |
| `cargo clippy -p pub-sync -- -W clippy::missing_docs_in_private_items` | 0 undocumented private item(s) |
| `pub-sync --help` | exit 0 |
| `cargo publish --dry-run --locked -p pub-sync` (with --allow-dirty: the tree has uncommitted changes) | fails |
| `cargo +1.98 check --locked -p pub-sync` (MSRV) | pass |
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
   "bin/pub-sync/src/main.rs": "e65ae0cf2fe4b8f7551d2616d57414edcddeda332ff09a25439450a8f8ee14ba"
  }
 },
 "package": "pub-sync",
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
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb",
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
    "manifest:dependencies": "c89a632c797baedf8bfba4c6dcf738b1de08403ea8c8b86fb1f25b9b9ba3d9d5",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c075d476f6099ac5db45f467aef73c3c8adf2e6a67b755b57ec72ef1fb0cbb05",
    "workflows": "8457369b18ddb645313fcae4864a8e47cc7a0babe5c8e0b1285a649c4fd5158b"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
    "usage": "f3d8fd1dd7454e0d78ca4c11783aa11c711fa04a8be7d77b1a51bcc9e8d13c7b"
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
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
    "usage": "f3d8fd1dd7454e0d78ca4c11783aa11c711fa04a8be7d77b1a51bcc9e8d13c7b"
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
    "readme:commands": "d771044a4282755f63a3b26680eef0d2b0a0a8946f375b1a45de643d393d41e5",
    "usage": "f3d8fd1dd7454e0d78ca4c11783aa11c711fa04a8be7d77b1a51bcc9e8d13c7b"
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
   "judged_in": "0.6.2",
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
