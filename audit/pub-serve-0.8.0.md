---
package: pub-serve
version: 0.8.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a01c11f435e1e8ec8b36ca5948b750e30ecaac0b
last-release: pub-serve-v0.7.0
---

# Quality audit: pub-serve 0.8.0

Prepared by `pubrules audit prepare` at `a01c11f` plus uncommitted changes, against the Rust crate standard named above. pub-serve is a command-line tool (binary only): section 9 applies. 0.8.0 is the version to release (`pubrel next --package pub-serve`), after `pub-serve-v0.7.0`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 9 rules that need judgement were then judged by Claude for what changed since 0.7.0, and 6 verdicts are carried.

The program itself has not changed since 0.7.0. What it serves has, through publet-net 0.8.0. The route for a proof now sends the path of a Merkle proof as JSON, which a client can check, where it sent the server's finding. It answers 404 for a domain that the store does not declare.

## Blocks a release

None.

## Falls short of the standard

1. **§9.1 README** (`README.md`). carried from 0.7.0: the README has no why this tool section.
2. **§9.1 README** (`README.md`). carried from 0.7.0: the README has no related tools section.
3. **§9.1 README** (`README.md`). carried from 0.7.0: the README has no installation section.
4. **§9.1 README** (`README.md`). carried from 0.7.0: the README has no Minimum Rust version section.
5. **§10.1 Writing** (`README.md`). carried from 0.7.0: README paragraphs join two ideas with a semicolon (the lines under §10.1 below).

## Worth considering

6. **§3.2 property tests** (`bin/pub-serve/Cargo.toml`). proptest is not a dev-dependency.

0.7.0's finding 7, that the `proof` route proves nothing to the client, is fixed in publet-net 0.8.0.

## Judged rules

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.7.0. The program has no vectors of its own. The workspace's `vectors/` are checked by `make vectors-check`, which passes (Checks run).

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Not applicable, as at 0.7.0: no established tool implements this program. The Gherkin suite is the outside check. It drives the binary only through `PUBLET_BIN_DIR`, and checks a proof it serves in Python.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. What it reads from a request is as at 0.7.0: identifiers, which `cid_parse` fuzzes, integers, and the body of an offer, which `object_parse` fuzzes. The new target, `membership_proof`, is for the client's side of a proof.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, membership_proof, object_parse, signature_verify, wire_unpack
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

Verdict: Met. `SECURITY.md` says how to report privately, which check runs when, and which bugs fuzzing found. What changed since 0.7.0 is the supported versions of the libraries, a row for publet-store, and the fuzzing paragraph, which names a peer's proof of membership. In the workflows, pinned versions moved and the change notes job was added. That job reports and gates nothing, and the checks the document names still run from `ci.yml`. The one reader it lists without a target is publet-graph's `Attested::read`.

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

<!-- rule 9.1 review -->
### §9.1 Its documentation is its README and its `--help`

Verdict: Falls short, as at 0.7.0 (findings 1 to 4). The README's section Serving and syncing shows the command and agrees with `--help`. It now says how a replica comes to be served.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Proofs | Guards | Status | Licence
<!-- /rule -->

<!-- rule 9.3 review -->
### §9.3 Its versioned interface is what users depend on

Verdict: Met. Its versioned interface is its command line, its exit codes and the routes it serves. The command line and the exit codes did not change. The new answer of the proof route, and the 404 for a domain not declared, are in a `changed` row, so the version is 0.8.0.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met. `--help` exits 0 and prints 22 lines on stdout: the summary, an example, usage, options and exit codes. It is as at 0.7.0.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub-serve --help` exits 0 and prints 22 lines to stdout, nothing to stderr
- no USAGE or HELP string constant in the sources, so the usage text was not compared with the last release: read `--help`
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, as at 0.7.0 (finding 5): README paragraphs join two ideas with a semicolon, on the lines the machine lists. The sentences that the README gained are plain.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.7.0, so to judge again: `README.md`, `SECURITY.md`
- for every other file, 0.7.0's verdict stands: Verdict: Falls short, as at 0.6.2 (finding 5): README paragraphs join two ideas with a semicolon, on the lines the machine lists. The section Serving and syncing was rewritten. Its new sentences state one thing each, except the last, on `--proxy`, which is from before. The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something ...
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

## Carried from 0.7.0

<!-- rule 3.2 carried -->
### §3.2 Property tests (carried from 0.7.0)

Verdict: Worth considering, as at 0.6.2 (finding 6): the program has no property tests of its own.

Neither the rule's words nor what it depends on (`manifest:dev-dependencies`, `each:sources`, `each:features`) changed since 0.7.0, whose report (`audit/pub-serve-0.7.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 3.4 carried -->
### §3.4 Every test says what it covers (carried from 0.7.0)

Verdict: Nothing to judge, as at 0.6.2: the program has no Rust tests.

Neither the rule's words nor what it depends on (`each:sources`, `each:features`) changed since 0.7.0, whose report (`audit/pub-serve-0.7.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.2 carried -->
### §9.2 Module docs still matter (carried from 0.7.0, as judged for 0.6.2)

Verdict: Met.

Neither the rule's words nor what it depends on (`each:sources`) changed since 0.6.2, whose report (`audit/pub-serve-0.6.2.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.4 carried -->
### §9.4 Its behaviour is tested end to end (carried from 0.7.0)

Verdict: Met.

Neither the rule's words nor what it depends on (`each:sources`, `each:features`) changed since 0.7.0, whose report (`audit/pub-serve-0.7.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.7 carried -->
### §9.7 `// covers:` comments (carried from 0.7.0)

Verdict: Nothing to judge, as at 0.6.2: no Rust tests in the program.

Neither the rule's words nor what it depends on (`each:sources`, `each:features`) changed since 0.7.0, whose report (`audit/pub-serve-0.7.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.7.0, as judged for 0.6.2)

Verdict: Nothing to judge: the README names no related tools (the §9.1 finding above).

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.2, whose report (`audit/pub-serve-0.6.2.md`) gives the reasons.
<!-- /rule -->

## Sections met

- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p pub-serve --no-deps` | pass |
| `cargo clippy -p pub-serve --all-targets` | pass |
| `cargo clippy -p pub-serve -- -W clippy::missing_docs_in_private_items` | 0 undocumented private item(s) |
| `pub-serve --help` | exit 0 |
| `cargo publish --dry-run --locked -p pub-serve` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p pub-serve` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |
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
   "README.md": "6eb42b05f7f394f9468287baf650876e5e7c598ad97e01bc458597988c735dd3",
   "SECURITY.md": "5767857d3797a44598f7d89600db7c72ffa975b4b99b8f83e3402dae7a36ab3f"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "bin/pub-serve/src/main.rs": "5771c15852f74d045045010f900403d3be95774847e343c86a6cf82bbb8235c6"
  }
 },
 "package": "pub-serve",
 "rules": {
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "3.1": {
   "parts": {
    "testdata": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "tests": "1b30a97c5d98d518ce69231418ebb1a6a3595655e55e2ab1eeb8daaac38596ae"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "judged_in": "0.7.0",
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb"
   },
   "status": "carried",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "de602b621975225ce108f16075ceaba8cefc28f08125acdc115e36aa3479ebbb",
    "tests": "1b30a97c5d98d518ce69231418ebb1a6a3595655e55e2ab1eeb8daaac38596ae"
   },
   "status": "judged",
   "text": "0d68534cd0642375f3ec136c4474fc1c8af2b375092a2dd13d200467a9568be2"
  },
  "3.4": {
   "judged_in": "0.7.0",
   "parts": {},
   "status": "carried",
   "text": "71376b49ec2616e319b7a929ceaf1c94549cc55ab180bbf275f33732a9303b4a"
  },
  "4.1": {
   "parts": {
    "fuzz": "fd79cdf0e010c716b1f1b35309850a28e3fbcd3f83a143c9bad8fd5b2224a903"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "6eb42b05f7f394f9468287baf650876e5e7c598ad97e01bc458597988c735dd3"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "9ddda69b622f2659ecbe36684efebb83d1bbed96c14812521f4d8bba8ac7ab6b",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "36c1393450ce55ca766b799bb82852615ea7d10f2c7957d762377a02ef9a0319",
    "workflows": "0ce5f05591d5f3dc69fd230eb7e5d45658b3b729d43e34372dc48d28dbb8be9a"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "1035a72596feff23bfc91fe053a87450c64469f8a17626fa0e75d2c21a09b8c8"
   },
   "status": "judged",
   "text": "6b1bfdcd02375dab61098a3388d399f682f06f85b2bf3624ef04d195660af48e"
  },
  "9.2": {
   "judged_in": "0.6.2",
   "parts": {},
   "status": "carried",
   "text": "5fbdd5009f148a9134d00939fddadefda9851a3e1b8daf7116a527fb59efb95c"
  },
  "9.3": {
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "1035a72596feff23bfc91fe053a87450c64469f8a17626fa0e75d2c21a09b8c8"
   },
   "status": "judged",
   "text": "72bf18612ced655e4fb551539145a00b9a755fe493e5dd99f4aa5a302e8875da"
  },
  "9.4": {
   "judged_in": "0.7.0",
   "parts": {},
   "status": "carried",
   "text": "1e8f2936e7cb8f9cca9ea3b0872f39af40599ed3a42c75e29ff0ffba548001df"
  },
  "9.5": {
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "1035a72596feff23bfc91fe053a87450c64469f8a17626fa0e75d2c21a09b8c8"
   },
   "status": "judged",
   "text": "01236a89e574f18234282104fbe072a26d61fd6f299a5fb817113b603d076947"
  },
  "9.7": {
   "judged_in": "0.7.0",
   "parts": {},
   "status": "carried",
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
