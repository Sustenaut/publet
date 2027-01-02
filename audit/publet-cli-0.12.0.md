---
package: publet-cli
version: 0.12.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: a01c11f435e1e8ec8b36ca5948b750e30ecaac0b
last-release: v0.11.1
---

# Quality audit: publet-cli 0.12.0

Prepared by `pubrules audit prepare` at `a01c11f` plus uncommitted changes, against the Rust crate standard named above. publet-cli is a command-line tool (binary only): section 9 applies. 0.12.0 is the version to release (`pubrel next --package publet-cli`), after `v0.11.1`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 11 rules that need judgement were then judged by Claude for what changed since 0.11.1 (`git diff v0.11.1..HEAD -- porcelain`), which is one function of `porcelain/src/main.rs`, and 4 verdicts are carried.

0.12.0 changes `pub sync`. It gives up on a peer that sends nothing for a minute, and refuses an answer over 256 MiB unless `--max-pack=BYTES` allows more. A `changed` row records that, because a domain over 256 MiB that 0.11.1 took in is now refused.

## Blocks a release

None. The finding of the prepare, RS-PKG-01, is that publet-net 0.8.0 is not on crates.io yet: see Sections met.

## Falls short of the standard

1. **§9.1 README** (`README.md`). carried from 0.11.1: the README has no why this tool section.
2. **§9.1 README** (`README.md`). carried from 0.11.1: the README has no related tools section.
3. **§9.1 README** (`README.md`). carried from 0.11.1: the README has no installation section.
4. **§9.1 README** (`README.md`). carried from 0.11.1: the README has no Minimum Rust version section.
5. **§4.1 fuzz targets**. carried from 0.11.1, unchanged: `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target.
6. **§9.4 end-to-end tests**. carried from 0.11.1: no scenario runs `pub witness`.
7. **§10.1 Writing** (`README.md`). carried from 0.11.1: README paragraphs join two ideas with a semicolon (the lines under §10.1 below).

## Worth considering

8. **§3.2 property tests** (`porcelain/Cargo.toml`). proptest is not a dev-dependency.
9. **§9.2 module docs**. carried from 0.11.1: 333 private items have no docs (`clippy::missing_docs_in_private_items`), the first under Judged rules.
10. **§9.4 end-to-end tests** (`tests/features/porcelain/attest.feature`). carried from 0.11.1: no scenario runs `pub bundle` after the cutoff.
11. **§9.4 end-to-end tests** (`tests/features/scenarios/two_node_sync.feature`). No scenario runs `pub sync --max-pack`. The one for the limit runs `pub-sync`, which passes the same `Limits` to the same client.
12. **§9.5 usage text** (`porcelain/src/main.rs`). carried from 0.11.1: `pub key --help` names no subcommand and no flag of its own, only the common options. `pub key link` and its flags are printed only in `KEY_USAGE`, after an unknown subcommand, and only inside a workspace.
13. **§9.5 usage text** (`porcelain/src/main.rs`). `pub sync --help` names only the common options too. `--peer`, `--to`, `--proxy` and the new `--max-pack` are not in it. The README names `--max-pack`.
14. **A peer that sends slowly can hold `pub sync` for long** (`crates/publet-net/src/client.rs`). `Limits::read` starts again with each piece that arrives, so a peer that sends a little within each minute is not given up on. What it can send is bounded by the largest answer, and the time is not. A limit on the whole answer would bound it, and would refuse a large domain over a slow line.

§9.3 and §9.5 are carried, because the program's usage text did not change. `--max-pack` is a new flag all the same. It is in an `added` row, and the limits in a `changed` row, so §9.3 is met. Finding 14 is the new one under §9.5.

## Judged rules

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, as at 0.11.1. The program has no vectors of its own. The workspace's `vectors/` are checked by `make vectors-check`, which passes (Checks run).

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Worth considering, as at 0.11.1 (finding 9). The change parses one number.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- changed since 0.11.1, so to judge again: `porcelain/src/main.rs`
- for every other file, 0.11.0's verdict stands: Verdict: Worth considering, as at 0.10.0 (finding 9).
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met, as at 0.11.1. No dev-dependency and no test of the program changed.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: tempfile
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met, as at 0.11.1 (optional for a program, §9.7).

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- changed since 0.11.1, so to judge again: `porcelain/src/main.rs`
- for every other file, 0.11.0's verdict stands: Verdict: Met, as at 0.10.0 (optional for a program, §9.7).
- 0 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Falls short, as at 0.11.1 (finding 6). The change adds no reader to the program. What it reads from a peer goes through publet-net. The new target, `membership_proof`, is for a proof, which `pub` does not ask for.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, domain_records, log_verify, membership_proof, object_parse, signature_verify, wire_unpack
- no `pub` or `pub(crate)` function whose name says it parses, reads, decodes or verifies takes `&str`, `&[u8]` or a reader: is any other function given outside input?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Falls short, as at 0.11.1, by the four README sections §9.1 lists (findings 1 to 4).

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. `SECURITY.md` gives the private reporting route and a row for publet-cli, says which check runs when, and lists the five bugs fuzzing found. What changed since 0.11.1 is the supported version of publet-net, now 0.8.x, and the fuzzing paragraph, which names a peer's proof that an object is in a domain. No workflow changed, and release.json did not.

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

<!-- rule 9.2 review -->
### §9.2 Module docs still matter

Verdict: Met for module docs, as at 0.11.1, with undocumented private items worth considering (finding 10). Their number did not change.

The standard, section 9. Crates that are command-line tools: **Module docs still matter.** `//!` docs on `main.rs` and each module say what it does and why, for whoever maintains it. Section 2's rules apply to anything `pub` that another module relies on, with these changes: - `#![deny(missing_docs)]` checks nothing in a binary, because nothing is exported. Find undocumented items with `cargo clippy -- -W clippy::missing_docs_in_private_items`. - Doctests do not run in a binary target, so section 2's example rule does not apply. The README's example commands and the functional scenarios take their place.

What the machine found:
- changed since 0.11.1, so to judge again: `porcelain/src/main.rs`
- for every other file, 0.11.0's verdict stands: Verdict: Met for module docs, as at 0.10.0, with undocumented private items worth considering (finding 10).
- `porcelain/src/attest.rs:345`: missing documentation for a function
- `porcelain/src/build.rs:37`: missing documentation for a constant
- `porcelain/src/build.rs:52`: missing documentation for a constant
- `porcelain/src/build.rs:261`: missing documentation for a field
- `porcelain/src/build.rs:262`: missing documentation for a field
- `porcelain/src/build.rs:263`: missing documentation for a field
- `porcelain/src/build.rs:264`: missing documentation for a field
- `porcelain/src/build.rs:265`: missing documentation for a field
- `porcelain/src/build.rs:269`: missing documentation for a method
- `porcelain/src/build.rs:274`: missing documentation for a function
<!-- /rule -->

<!-- rule 9.4 review -->
### §9.4 Its behaviour is tested end to end

Verdict: Falls short, as at 0.11.1 (finding 7): only `pub witness` is run by no scenario. `pub sync` is run by scenarios, though not with `--max-pack` (finding 12).

The standard, section 9. Crates that are command-line tools: **Its behaviour is tested end to end.** That means a functional suite (pubrules' Gherkin plugin) that runs the built binary as a user would, in addition to unit tests.

What the machine found:
- changed since 0.11.1, so to judge again: `porcelain/src/main.rs`
- for every other file, 0.11.0's verdict stands: Verdict: Falls short, as at 0.10.0 (finding 7): only `pub witness` is run by no scenario.
- tests/features has 3 feature files
<!-- /rule -->

<!-- rule 9.7 review -->
### §9.7 `// covers:` comments

Verdict: Met, as at 0.11.1: optional for a program, and none are added in `porcelain/`.

The standard, section 9. Crates that are command-line tools: **`// covers:` comments** may name module-private items by their module path (`api::allowed`). `TESTING.md` and the doc-coverage guard are for libraries, and are not required of a binary.

What the machine found:
- changed since 0.11.1, so to judge again: `porcelain/src/main.rs`
- for every other file, 0.11.0's verdict stands: Verdict: Met, as at 0.10.0: optional for a program, and none are added in `porcelain/`.
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Falls short, as at 0.11.1 (finding 8): README paragraphs join two ideas with a semicolon, on the lines the machine lists. The sentences that the README gained are plain.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- changed since 0.11.1, so to judge again: `README.md`, `SECURITY.md`, `porcelain/src/main.rs`
- for every other file, 0.11.0's verdict stands: Verdict: Falls short, as at 0.10.0 (finding 8): README paragraphs join two ideas with a semicolon, on the lines the machine lists.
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
- and 41 more
<!-- /rule -->

## Carried from 0.11.1

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.11.1, as judged for 0.11.0)

Verdict: Falls short, by the four README sections (findings 1 to 4) as at 0.10.0, as at 0.10.0.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.11.1, as judged for 0.11.0)

Verdict: Met.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.11.1, as judged for 0.11.0)

Verdict: Met, with finding 12 worth considering.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.11.1, as judged for 0.6.1)

Verdict: Nothing to judge: the README names no related tools (finding 6), as at 0.6.0.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.1, whose report (`audit/publet-cli-0.6.1.md`) gives the reasons.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-net 0.8.0 is on crates.io.** The prepare for this version found `cargo publish --dry-run -p publet-cli` failing, because crates.io's publet-net 0.7.0 has no `Limits`, which the program uses. Packaged together, as in the joint dry run under Checks run, all four build, each against the packages of the others and not against the workspace. The release cuts them together. Publish publet-net first.
- **§9, metadata:** `documentation` points at the README.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** §1.1, §1.2, §1.3, §1.4, §1.5, §1.6, §1.7, §1.8, §1.9, §2.1, §2.2, §2.3, §2.4, §2.5, §2.6, §2.7, §5.4.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p publet-cli --no-deps` | pass |
| `cargo clippy -p publet-cli --all-targets` | pass |
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items` | 333 undocumented private item(s) |
| `pub --help` | exit 0 |
| `cargo publish --dry-run --locked -p publet-cli` (with --allow-dirty: the tree has uncommitted changes) | fails |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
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
   "README.md": "2d44ac5219263d390b60ab6f84c01eb178f8e68899b4c05fefda0e810032b646",
   "SECURITY.md": "5767857d3797a44598f7d89600db7c72ffa975b4b99b8f83e3402dae7a36ab3f"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "72d4adf2a5651ee5c84d337880a3825e6331f70a9c5e12a3d1a3cd6135d41916",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "porcelain/src/annotate.rs": "b00ceb978d6285b3a8c0964cf07b34358bbb73ed670ab16168e4c96f8c56fe36",
   "porcelain/src/attest.rs": "281e36770bc2af2eb81124a16166d6202d1d8cd6d8a334d71e43e57a158b6c34",
   "porcelain/src/build.rs": "d2386f55c220bbd342d00e1bfe1940205ad5008dffcd079f7b45d7ec0fa5f6ea",
   "porcelain/src/bundle.rs": "335353f3d573b79c459a050b157ec45aa664cf366aaef53a6c954317513c0ba3",
   "porcelain/src/compose.rs": "b4068c792b8557598b742010bc7e9df81577adbead956ca357da02eee6037d7d",
   "porcelain/src/corpus.rs": "c964eef6049fbaac0d783aeae4ed439494307bae634aa251bc754c3561a3b0b2",
   "porcelain/src/document.rs": "b1969544672e221335197fe205050cf21d7053577c4970bfc8b114324a1e8398",
   "porcelain/src/domain.rs": "da79ec6c31f20fef96690911ecc126d1c78e0f47c40708e56bd9b32f98d48bbc",
   "porcelain/src/env.rs": "63dbce21cd6c2149eabb570695bd9a312e7ce11688127e2ac438a1f2bddfcfe5",
   "porcelain/src/get.rs": "b0f294b384e2e005c77b63ee0d3aabb3c020bac938dd3433b6b6bab4500c04c4",
   "porcelain/src/main.rs": "a96e8c9160a5e938c2c4d7a9121e214fe3e4e011dfca1fc8ca8950dc963f7a46",
   "porcelain/src/make_public.rs": "12954451d6164aeec457f75ea443e19fc1c62df1ef93055903e1bbf02cf6a981",
   "porcelain/src/payload.rs": "2344b5ae57c457a7a9ed6d2cc4bfcaf1cd33bae1b701da938817235fb046dea9",
   "porcelain/src/policy.rs": "1af7fd7fa148c7b3bed7e9c45e329ca56b1b2744c660663926cdd61326e8d4a3",
   "porcelain/src/propose.rs": "aa81d33c3d8ed6171570b48d2526d619d2f9d530e04b40da2d7ed9aa0204e81f",
   "porcelain/src/read.rs": "9912de1d6298f6c20cbe39f8898e3c003aa1a42b645d9ed64035f526278ddd81",
   "porcelain/src/relate.rs": "b17610f37063688ea0cca98830db5358845b63c35ced1d1b179401c27a468bc7",
   "porcelain/src/render.rs": "67f4408374014fcb3fb55750bc497515ad79d3daa58b959f4a2fd5e978b18fae",
   "porcelain/src/requirement.rs": "b4ee588b174781a26ec1d964346669a161bc28248df800a5ee669f5810e84862",
   "porcelain/src/revise.rs": "6d11763b363a3863846c71ddc6544185bd0dfca421fc0092e143088c85b9d110",
   "porcelain/src/sign.rs": "bbbde7ba6d7fd34e785276193424754421e883ef34b4a1baaf6109d2b63b45b4",
   "porcelain/src/why.rs": "2f5bbc7da3bbb2b11d9d358acfcda7dadbe4e83856b7603db0dd3630d71d23d6",
   "porcelain/src/workspace.rs": "fc1ef51e3f69ca6a5f320af33c003a38b46c222cc19d7fb7951f22bdac8deab9"
  }
 },
 "package": "publet-cli",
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
   "parts": {
    "manifest:dev-dependencies": "db9329acead744a739ba19ec0968888659d2a7c336db867dd5d90a714dfde593"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "db9329acead744a739ba19ec0968888659d2a7c336db867dd5d90a714dfde593",
    "tests": "1b30a97c5d98d518ce69231418ebb1a6a3595655e55e2ab1eeb8daaac38596ae"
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
    "fuzz": "fd79cdf0e010c716b1f1b35309850a28e3fbcd3f83a143c9bad8fd5b2224a903"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "2d44ac5219263d390b60ab6f84c01eb178f8e68899b4c05fefda0e810032b646"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "a503c3e8f9338842ddb3b05721db1094919970fd744652775a84bbac8157e942",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "36c1393450ce55ca766b799bb82852615ea7d10f2c7957d762377a02ef9a0319",
    "workflows": "0ce5f05591d5f3dc69fd230eb7e5d45658b3b729d43e34372dc48d28dbb8be9a"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  },
  "9.1": {
   "judged_in": "0.11.0",
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "dd9187f7f2f322d863ac8dde2bae450e9afc890e897b4ac734db70734ebbf38f"
   },
   "status": "carried",
   "text": "6b1bfdcd02375dab61098a3388d399f682f06f85b2bf3624ef04d195660af48e"
  },
  "9.2": {
   "parts": {},
   "status": "judged",
   "text": "5fbdd5009f148a9134d00939fddadefda9851a3e1b8daf7116a527fb59efb95c"
  },
  "9.3": {
   "judged_in": "0.11.0",
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "dd9187f7f2f322d863ac8dde2bae450e9afc890e897b4ac734db70734ebbf38f"
   },
   "status": "carried",
   "text": "72bf18612ced655e4fb551539145a00b9a755fe493e5dd99f4aa5a302e8875da"
  },
  "9.4": {
   "parts": {},
   "status": "judged",
   "text": "1e8f2936e7cb8f9cca9ea3b0872f39af40599ed3a42c75e29ff0ffba548001df"
  },
  "9.5": {
   "judged_in": "0.11.0",
   "parts": {
    "readme:commands": "fcc08732589e7f386aa690f247419fdb21e1bfd9d90ec9cc8433fa558f584f7f",
    "usage": "dd9187f7f2f322d863ac8dde2bae450e9afc890e897b4ac734db70734ebbf38f"
   },
   "status": "carried",
   "text": "01236a89e574f18234282104fbe072a26d61fd6f299a5fb817113b603d076947"
  },
  "9.7": {
   "parts": {},
   "status": "judged",
   "text": "eb462ebaa1c25054d361e00fe7127cfad8d5d45b8751c7753b7441e33cf970fe"
  },
  "9.8": {
   "judged_in": "0.6.1",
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
