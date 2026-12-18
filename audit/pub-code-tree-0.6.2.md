---
package: pub-code-tree
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: pubrules audit prepare (pubrules 0.64.1)
commit: 3d617bebcc9f02ed77ce1899dffce239986650ab
last-release: none
---

# Quality audit: pub-code-tree 0.6.2

Prepared by `pubrules audit prepare` at `3d617be` plus uncommitted changes, against the Rust crate standard named above. pub-code-tree is a command-line tool (binary only): section 9 applies. 0.6.2 is the version to release (`pubrel next --package pub-code-tree`), after no earlier release.

Every rule a machine can decide is decided below, each finding with its file and line. 15 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package pub-code-tree` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§9.1 README** (`README.md`). the README has no why this tool section.
2. **§9.1 README** (`README.md`). the README has no related tools section.
3. **§9.1 README** (`README.md`). the README has no installation section.
4. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
5. **§9.4 end-to-end tests**. no scenario runs `pub-code-tree` beyond `command_line.feature`; its own behaviour is tested only by unit tests.
6. **§10.1 Writing** (`README.md`). README paragraphs join two ideas with a semicolon (the lines under §10.1 below), as at publet-cli 0.6.1.

## Worth considering

7. **§3.2 property tests** (`bin/pub-code-tree/Cargo.toml`). proptest is not a dev-dependency.
8. **§9.2 module docs**. 15 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review.

## Needs review

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met. The program has no vectors of its own. The workspace's `vectors/` (RFC 4648 identifiers, canonical CBOR, signing messages) are checked by `make vectors-check`, which passes (Checks run). Its scenarios are this implementation's own, not part of the conformance suite.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering (the §3.2 finding above): the program has no property tests of its own. It is a thin command line over `publet-core`, `publet-algorithms`, and `publet-core`, `publet-algorithms` have property tests for the logic it calls.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Not applicable: no established tool implements this program. The Gherkin suite is the outside check: it drives the binary only through `PUBLET_BIN_DIR`, so a second implementation is compared with this one on the same scenarios.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met as optional for a program (§9.7): its 11 unit tests carry no `// covers:` comments. Spot-checked: each test's name states the case it checks, and its body checks that case.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. It reads a Rust source file, typed by the person running it, and parses it with `syn`, a parser the Rust ecosystem fuzzes upstream. It is the owner's own source, not a peer's bytes.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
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

Verdict: Met. The repository's `SECURITY.md` gives private reporting, what is checked and when (cargo deny, cargo vet and OSV-Scanner in ci.yml on pull requests, pushes and a schedule), that `unsafe` is forbidden, what is fuzzed, what is not yet (`publet_net::wire::unpack`), and the four bugs fuzzing found.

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
- `SECURITY.md:69`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:70`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 9.1 review -->
### §9.1 Its documentation is its README and its `--help`

Verdict: Falls short (the §9.1 README findings above): the repository README has no Why this tool, Related tools, Installation or Minimum Rust version heading, as publet-cli's 0.6.1 audit found. The README does not name `pub-code-tree`; its `--help` (20 lines) is its documentation: summary, usage, examples first, every option and the exit table.

The standard, section 9. Crates that are command-line tools: **Its documentation is its README and its `--help`.** docs.rs renders no pages for a binary-only crate. The README carries what section 1 puts in the crate root: - what the tool is for, and its central use as a runnable command; - an overview of its commands; - why this tool; - related tools; - installation; - Minimum Rust version; - versioning. `--help` names every command and flag, and the README agrees with it.

What the machine found:
- `README.md`: sections publet | Getting started | Reproducibility | Layout | Testing | Cross-architecture determinism | The store | The `pub` command | Security | Versions and releases | Serving and syncing | Optional layers | Conformance | Guards | Status | Licence
<!-- /rule -->

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Worth considering (the §9.2 finding above): private items without docs, listed by the machine. The module docs say what the program does.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- `bin/pub-code-tree/src/main.rs:59`: missing documentation for an associated function
- `bin/pub-code-tree/src/main.rs:129`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:130`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:131`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:132`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:133`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:134`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:135`: missing documentation for a field
- `bin/pub-code-tree/src/main.rs:139`: missing documentation for an associated function
- `bin/pub-code-tree/src/main.rs:165`: missing documentation for a method
<!-- /rule -->

<!-- rule 9.3 review -->
### §9.3 Its versioned interface is what users depend on

Verdict: Met. Its versioned interface is its command line as `--describe` prints it, its stdout bytes and its exit codes. This release changes the command line and exit codes, and the `changed` row records it (`20261218T090000Z-command-line-rules.json`): "Follows the pub* command-line rules through publet-args: -h/--help on stdout, -V/--version as one line, --describe (pubcli.describe/1), the common options -q, -v, -d, --no-input and --no-color, options as --name VALUE or...". The exit table is in the README and `conformance/README.md`.

The standard, section 9. Crates that are command-line tools: **Its versioned interface is what users depend on:** - commands and flags; - exit codes; - output meant for scripts; - the configuration files it reads. The README or a dedicated document names that interface. A change to it is recorded as `changed` or `removed`, like an API break. cargo-semver-checks does not apply, because there is no library API.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Falls short (finding added above). Traced by running all 750 scenarios through wrappers that log each program run: 4 scenarios run `pub-code-tree`, 0 of them outside `command_line.feature`. Only the common surface (help, version, `--describe`, unknown option) is tested end to end. Its own behaviour is covered by 11 unit tests, not by a scenario that runs it.

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.5 review -->
### §9.5 Its usage text is documentation

Verdict: Met. `--help` exits 0 and prints 20 lines on stdout: summary, usage, examples first, the options and the exit table. publet-args builds it from `PROGRAM`, which is why the machine found no usage string to compare. This release changes it from the 0.6.1 text (common options, `--describe`, the exit table), and the `changed` row records that.

The standard, section 9. Crates that are command-line tools: **Its usage text is documentation.** The `--help` output, usually a string constant, is held to the same standard as the README. `--help` exits 0 and prints to stdout.

What the machine found:
- `pub-code-tree --help` exits 0 and prints 20 lines to stdout, nothing to stderr
- no USAGE or HELP string constant in the sources, so the usage text was not compared with the last release: read `--help`
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Met: optional for a program. Its 11 unit tests have none.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 9.8 review -->
### §9.8 Related tools

Verdict: Nothing to judge: the README names no related tools (the §9.1 finding above).

The standard, section 9. Crates that are command-line tools: **Related tools** may include tools that are not Rust crates. Name the version or date checked, and how: their documentation, their source, or a run.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short (finding added above), as at publet-cli 0.6.1: README paragraphs join two ideas with a semicolon (the lines the machine lists). The program's own text (module docs and its help in `PROGRAM`) is plain, one idea per sentence.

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
- `README.md:562`: two ideas joined by a semicolon
- `README.md:571`: two ideas joined by a semicolon
- and 5 more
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
| `cargo doc -p pub-code-tree --no-deps` | pass |
| `cargo clippy -p pub-code-tree --all-targets` | pass |
| `cargo clippy -p pub-code-tree -- -W clippy::missing_docs_in_private_items` | 15 undocumented private item(s) |
| `pub-code-tree --help` | exit 0 |
| `cargo publish --dry-run --locked -p pub-code-tree` (with --allow-dirty: the tree has uncommitted changes) | pass |
| `cargo +1.98 check --locked -p pub-code-tree` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "3d617bebcc9f02ed77ce1899dffce239986650ab",
 "files": {
  "each:docs": {
   "README.md": "700c56a4121dda97e16e65980e3687746d467509c18a20db5abede991728ac3d",
   "SECURITY.md": "158737bb62f885f34869501efc790c7e583c56ab65734dcb38395a8ba1c6b118"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "bin/pub-code-tree/src/main.rs": "fd36b9eee07818f88b9315817812491eb9b6a5af660035fee04059e5d1b4dae0"
  }
 },
 "package": "pub-code-tree",
 "rules": {
  "10.1": {
   "parts": {},
   "status": "judged",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "3.1": {
   "parts": {
    "testdata": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "tests": "693f7250fe552c51310ed885f844419a45bba9fdd730fcb48f07afad6ce8d40b"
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
    "tests": "693f7250fe552c51310ed885f844419a45bba9fdd730fcb48f07afad6ce8d40b"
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
    "fuzz": "d3ad078535fd47de9339dc3c73187210d5199960087b9a0dc7096f05c04e03c5"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "700c56a4121dda97e16e65980e3687746d467509c18a20db5abede991728ac3d"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "4541e4026113600ab09916ee7b71e349fe534a8a0508cc585890f748b1896dcf",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "bba0dcf44e7d90405ecf77e1286ef0503ef67e6f0fbe764f14c95e0493a75d40",
    "workflows": "9c20592302b0918b45ef8f2193c1ee7c78278d073dd581054751411050b50274"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "parts": {
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "071d7cc5640fe17fd34079ea8b42a62758463501853a3b6de63f9279c1d5c1df"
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
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "071d7cc5640fe17fd34079ea8b42a62758463501853a3b6de63f9279c1d5c1df"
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
    "readme:commands": "8a0d3e4e2733960d40debede29c141a3bca8b3e3a2162cf986c448f771c66054",
    "usage": "071d7cc5640fe17fd34079ea8b42a62758463501853a3b6de63f9279c1d5c1df"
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
   "parts": {
    "lock:related": "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a",
    "readme:related": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
   },
   "status": "judged",
   "text": "1e7dea5f62a02feebee889e972d98a4aca988963d4452a5e8a1792c82b834ca6"
  }
 },
 "version": 1
}
```
