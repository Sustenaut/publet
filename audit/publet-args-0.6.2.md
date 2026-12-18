---
package: publet-args
version: 0.6.2
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-18
auditor: pubrules audit prepare (pubrules 0.64.1)
commit: fdc3c84442ddb5377c0ef19d787d64b88c3e1cb6
last-release: none
---

# Quality audit: publet-args 0.6.2

Prepared by `pubrules audit prepare` at `fdc3c84`, against the Rust crate standard named above. publet-args is a library. 0.6.2 is the version to release (`pubrel next --package publet-args`), after no earlier release.

Every rule a machine can decide is decided below, each finding with its file and line. 19 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package publet-args` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None.

## Falls short of the standard

1. **§1.9 Versioning** (`crates/publet-args/src/lib.rs:166`). the Versioning section does not say the public API is checked against the last release.
2. **§1.6 Related crates** (`crates/publet-args/src/lib.rs:143`). each row rests on reading the crate's documentation at the version shown, not on a check run; give each parser the `pubcli check` probes, or the rules' own cases, and record what it did.

## Worth considering

None.

## Needs review

<!-- rule 1.1 review -->
### §1.1 One sentence on what the crate is for

Verdict: Met. The first sentence says what the crate is for (the command line every publet program shares, by the pub* command-line rules), and a whole program follows as its central use. The example is `no_run` because it reads the process's arguments and exits.

The standard, section 1. Crate documentation, in `lib.rs`: **One sentence on what the crate is for**, then a runnable example of its central use.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 1.2 review -->
### §1.2 Overview

Verdict: Met. The Overview lists what a program gets without writing it (both value forms, no abbreviations, usage errors with a suggestion, help, `NAME VERSION`, `--describe`, the common options, `NAME: message` failures), links `Args`, `Code`, `on_panic` and `Program::start`, and states the invariant: exit codes come only from the one table, and a panic exits 70.

The standard, section 1. Crate documentation, in `lib.rs`: **Overview:** the main types and functions, each linked, and the invariants they keep. A table works well for a crate of modules.

What the machine found:
- `crates/publet-args/src/lib.rs:34`: the Overview section
<!-- /rule -->

<!-- rule 1.3 review -->
### §1.3 A map of the rest of the page

Verdict: Met. The map links every section after it: Examples, Why this crate?, Related crates, Crate features, Minimum Rust version and Versioning.

The standard, section 1. Crate documentation, in `lib.rs`: **A map of the rest of the page**, with links to its sections.

What the machine found:
- `crates/publet-args/src/lib.rs:57`: 5 line(s) link to sections of the page before Examples: does the map cover the page?
<!-- /rule -->

<!-- rule 1.4 review -->
### §1.4 Examples

Verdict: Met. Two `## Example:` blocks: a program with commands (a local-write command gets `--check`, both value forms, several operands) and a dispatching porcelain through `Program::front`. Failures are shown on the items: `Program::parse_from` shows an unknown option refused, `Program::unknown_command` the did-you-mean line.

The standard, section 1. Crate documentation, in `lib.rs`: **Examples:** a cookbook of `## Example: <what it does>` blocks. They show edge cases and failures, not only the happy path: a rejected input, a boundary, a cycle, saturation.

What the machine found:
- `crates/publet-args/src/lib.rs:64`: the Examples section
<!-- /rule -->

<!-- rule 1.5 review -->
### §1.5 Why this crate?

Verdict: Met. Concrete: the rules fix one surface (spellings, examples-first help on stdout, `NAME VERSION`, `pubcli.describe/1`, one exit table) that a general parser gives none of, so each of 27 programs would configure it again and add crates to vouch for. It also says why this is not the pubcli crate (a pubcli release must never force a publet release).

The standard, section 1. Crate documentation, in `lib.rs`: **Why this crate?** What it does that a general-purpose crate would get wrong for this use. Say why, concretely.

What the machine found:
- `crates/publet-args/src/lib.rs:129`: the Why this crate? section
<!-- /rule -->

<!-- rule 1.6 review -->
### §1.6 Related crates

Verdict: Falls short (finding 2). The table names four parsers with the version read, and says plainly that each row rests on reading the crate's documentation at that version, not on a run. The standard asks for a check actually run (for example each parser given the `pubcli check` probes). The clap row was corrected during this audit: clap does not abbreviate long options by default.

The standard, section 1. Crate documentation, in `lib.rs`: **Related crates:** a table of crates doing similar jobs. Give the version checked and why this crate takes another approach. Every claim rests on a check that was actually run: an input tried, a root compared. A crate adopted rather than reimplemented is named too, as something this one builds on.

What the machine found:
- `crates/publet-args/src/lib.rs:143`: the Related crates section
- `crates/publet-args/src/lib.rs:150`: `clap` 4.6.10; not a dependency; crates.io: 4.6.10: is the claim checked by a run?
- `crates/publet-args/src/lib.rs:151`: `lexopt` 0.3.2; not a dependency; crates.io: 0.3.2: is the claim checked by a run?
- `crates/publet-args/src/lib.rs:152`: `pico-args` 0.5.0; not a dependency; crates.io: 0.5.0: is the claim checked by a run?
- `crates/publet-args/src/lib.rs:153`: `argh` 0.1.19; not a dependency; crates.io: 0.1.19: is the claim checked by a run?
<!-- /rule -->

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met. Every example now shows the program it uses. The only hidden lines are `# let _ = args;` and the end of a hidden `main` in the two `no_run` examples for `Program::start` and `Program::parse`, which name nothing a reader needs.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- `crates/publet-args/src/lib.rs:943`: `Program::start`'s example hides 2 setup line(s), from `# let _ = args;`
- `crates/publet-args/src/lib.rs:1020`: `Program::parse`'s example hides 2 setup line(s), from `# let _ = args;`
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Met. `Program::parse` says exactly what the error is: the exit code to end with, 0 after help, `--version` or `--describe`, 2 after a usage error, both already printed. `Program::start` and `Program::parse_from` refer to it, and `Program::front` says the same of its codes.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. Nothing outside the tests can panic: the workspace lints forbid `unwrap`, `expect` and indexing, and the code uses `.get()` throughout. `on_panic` documents that it turns any panic in the program into exit 70.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Not applicable. No traversal or proof, and the output does not depend on the platform (no paths, no locale).

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Not applicable. Nothing is read from the wire or a peer. Verbosity is a `u8` and operands are `String`s.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Not applicable as written: no RFC or published suite covers the pub* command-line contract. The independent check of the same contract is `pubcli check` (Sustenaut/pubcli, a separate Python implementation), which passed for all 27 programs when publet#158 was built. A CI scenario that runs it per program waits for publet's `cli` block in pubrules.json, which is not built yet.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met. Two properties: any list of words parses without a panic, through `Program::parse_from` and `Program::front`, and `--x=V` and `--x V` give the same value for any `V` that does not start with `-`.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Not applicable as a dev-dependency: no crate implements the pub* contract. Its oracle is `pubcli check`, used from outside (see §3.1).

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: proptest
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. Spot-checked all 8 `// covers:` comments: each test calls the items it names (`suggestions` names the private `closest`, in this module).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- `crates/publet-args/src/lib.rs:1488`: // covers: publet_args::Program::parse_from, publet_args::Args::value
- `crates/publet-args/src/lib.rs:1496`: // covers: publet_args::Program::parse_from
- `crates/publet-args/src/lib.rs:1503`: // covers: publet_args::Program::parse_from, publet_args::Args::flag
- `crates/publet-args/src/lib.rs:1512`: // covers: publet_args::Program::describe
- `crates/publet-args/src/lib.rs:1542`: // covers: publet_args::Program::front
- 8 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met without a fuzz target. The only outside input is the command line, which the person running the program types, not bytes from a peer. The property test `any_words_parse_without_panicking` gives both parsers arbitrary words.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Met. The README is short and differs from the crate docs: a Documentation link that says what the docs cover, Usage, one example (run as a doctest through `ReadmeDoctests`), Minimum Rust version, and Security with private reporting and a link to `SECURITY.md`.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `crates/publet-args/README.md`: sections publet-args | Documentation | Usage | Example | Minimum Rust version | Security
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. The repository's `SECURITY.md` gives private reporting, what is checked and when (cargo deny, cargo vet and OSV-Scanner in ci.yml on pull requests, pushes and a schedule), that `unsafe` is forbidden, and what fuzzing found. publet-args adds no dependency, so it adds nothing to vouch for.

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
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Met. Plain sentences, one idea each (the semicolon-joined lines were split during this audit), names exact, no "simply" or "just", and the Related crates table says its claims come from documentation, not runs.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

## Sections met

- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, MSRV:** the section states 1.98 and the policy.
- **§2, examples:** every example uses `?`, with the error plumbing hidden.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 27 items, 19 functions, 4 hidden setup line(s) |
| `cargo doc -p publet-args --no-deps` | pass |
| `cargo clippy -p publet-args --all-targets` | pass |
| `cargo test --doc -p publet-args` | pass (23 doctests) |
| crates.io: the newest release of each Related crates row | 4 asked: 0 newer |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-args` | pass |
| `cargo +1.98 check --locked -p publet-args` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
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
 "commit": "fdc3c84442ddb5377c0ef19d787d64b88c3e1cb6",
 "files": {
  "each:docs": {
   "SECURITY.md": "090897523912c6d8b5914487bfbe37dfdbe78962be801bcf958acbf6a18b01ca",
   "crates/publet-args/README.md": "ab357260df01445d78a848d181a3ac846595466fa064ab1bf25bbb8f09d0ab61"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-args/src/lib.rs": "01da8e7b258e7472812001c14d83c998e159324b21d226e7b9b0f84e33997f31"
  }
 },
 "package": "publet-args",
 "rules": {
  "1.1": {
   "parts": {
    "crate-docs": "449d77f12a27601671f227289699f9fcc5ce5369be019880e0c25ab49389e81f"
   },
   "status": "judged",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "parts": {
    "crate-docs": "449d77f12a27601671f227289699f9fcc5ce5369be019880e0c25ab49389e81f"
   },
   "status": "judged",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "parts": {
    "crate-docs": "449d77f12a27601671f227289699f9fcc5ce5369be019880e0c25ab49389e81f"
   },
   "status": "judged",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "parts": {
    "crate-docs": "449d77f12a27601671f227289699f9fcc5ce5369be019880e0c25ab49389e81f"
   },
   "status": "judged",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "parts": {
    "crate-docs": "449d77f12a27601671f227289699f9fcc5ce5369be019880e0c25ab49389e81f"
   },
   "status": "judged",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "parts": {
    "crate-docs:related": "f00430c7412ec30b92dab31b3d635db593ac7b7a8972c9e11b927900d150eb27",
    "lock:related": "f9a9cf20e70b95b08123039e3b86c8947a476312e29db65f4c983772db495fc3"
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
    "tests": "693f7250fe552c51310ed885f844419a45bba9fdd730fcb48f07afad6ce8d40b"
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
    "crate-docs": "449d77f12a27601671f227289699f9fcc5ce5369be019880e0c25ab49389e81f",
    "readme": "ab357260df01445d78a848d181a3ac846595466fa064ab1bf25bbb8f09d0ab61"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "07af7c2d013f21f16bf2d7158a06d4b906416b02ed1244f4150a29fa8e50554c",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "f1c5734d2be604b1d68c412a8724ad61facf2835b25ff95b1da23781f3a2e589",
    "workflows": "9c20592302b0918b45ef8f2193c1ee7c78278d073dd581054751411050b50274"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
