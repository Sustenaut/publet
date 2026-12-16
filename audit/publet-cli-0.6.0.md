---
package: publet-cli
version: 0.6.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-16
auditor: rust-crate-quality
commit: 7aebd45be664ed5b2a8c00d65cefb74bb42135b5
last-release: v0.5.1
---

# Quality audit: publet-cli 0.6.0

This report audits publet-cli at `40b093b` against the Rust crate standard
named above. `pubrules audit prepare` decided the rules a machine can decide.
The 14 rules that need judgement were then judged by reading `porcelain/src/`,
the README, SECURITY.md, `tests/features/` and `tests/steps/`, and the
changes since v0.5.1 (`git diff v0.5.1..HEAD -- porcelain crates bin`).
publet-cli is a command-line tool (binary only), so section 9 applies. It is
installed from git (`release.json`: `cargo install --locked --git
https://github.com/Sustenaut/publet --tag {tag} publet-cli`), or as the static
`pub` attached to each release. It is not on crates.io, so this release has no
`cargo publish`. The changes since v0.5.1 that reach users (#144 to #146):

- New keys are ML-DSA-87, and new objects are named by `sha2-384`. A key made
  earlier stays Ed25519, still signs and verifies, and warns on every
  signature. `.publet/signing.key` now names its algorithm (`mldsa87:<hex>`).
- `pub key new --kms=REF --public-key=FILE` registers a key a KMS holds. Such
  a key signs by `pub sign --prepare` and `pub sign --attach`. `pub key
  succeed` moves a workspace to a new ML-DSA-87 key, local or KMS-held.
- `pub corpus attest` signs an `attestation/1` of a corpus's legacy objects.
  A reader that sets `attest-trust` counts a legacy signature only when an
  attestation a trusted key signed covers it. `pub read` and `pub bundle` show
  an Ed25519 signature as `legacy` or `unattested`.

They are recorded as three `added` rows, three `changed` rows and one
`internal` row, which `pubrel next --package publet-cli` gives as 0.6.0.

This file should be committed with the release's changes.

Recorded at `7aebd45`: since `40b093b`, where the machine checks ran, that commit changed only docs and comments in publet-core and publet-algorithms and added a fuzz regression input, none of which this report's verdicts rest on.

## Blocks a release

None. The machine's one blocking finding, RS-PKG-01, is reclassified as
finding 1, as in the 0.2.2 to 0.5.1 audits. The reason still holds at this
commit, as finding 1 says.

## Falls short of the standard

1. **RS-PKG-01, packaging (reclassified from "Blocks a release").** `cargo
   publish --dry-run --locked -p publet-cli` fails. At this commit the error
   names `publet-algorithms = "^0.2.2"`, of which crates.io has only 0.2.1 and
   0.2.0. It does not name publet-core 0.3: the workspace still pins
   publet-core 0.2.1, and the version bumps come at `pubrel prepare`. Fixing
   that pin would not make the dry run pass. Six of the path dependencies
   are not on crates.io at all: publet-graph, publet-quantity, publet-eval,
   publet-domain, publet-store and publet-net (`cargo info` finds none of
   them). publet-cli itself is not on crates.io. `release.json` installs it
   from git at the tag, and `pubrules.json` lists only publet-core and
   publet-algorithms as published, so `make publish-check` does not run it.
   The failure cannot break a publish, because there is none. That is why
   it is not blocking. It still falls short of the rule, and of section 9's
   RS-PKG-02 (every dependency from crates.io). `porcelain/Cargo.toml` does
   not say `publish = false`. Carried forward from 0.5.1, finding 1. The
   decision it asks of a person is unchanged: `publish = false` with an
   exception in `pubrules.json`, or publishing the workspace crates.
2. **Section 5.1 and section 9, metadata (`porcelain/Cargo.toml`).** No
   `documentation`, `keywords`, `categories` or `include`. Carried forward
   from 0.5.1, finding 2.
3. **Section 9.1 and section 9.8, README and `--help`.** The README has no
   "Why this tool" and no "Related tools". With no related tools, section 9.8
   has nothing to judge. Carried forward from 0.5.1, finding 3. Installation
   and the minimum Rust version are in the README, as paragraphs under
   "Versions and releases" (`README.md:462`, `README.md:544`). They have no
   headings of their own, which is why the machine reports them missing.
   This release adds a new disagreement. `pub --help` lists `corpus
   init|status|upgrade|map|renderings|import` (`porcelain/src/main.rs:64`).
   The README (`README.md:207`) and the command itself also accept `attest`.
   The new `key` command is in `--help`.
4. **Section 9.5, usage text.** `pub --help` prints to stderr and exits 2.
   Carried forward from 0.5.1, finding 4. The new `pub key` prints its own
   usage (`KEY_USAGE`, `porcelain/src/sign.rs:245`) when no subcommand or an
   unknown one is given.
5. **Section 9.4, end-to-end tests.** No scenario runs `pub sync`, `pub
   witness`, `pub document` or `pub --help`. Carried forward from 0.5.1,
   finding 5. The new behaviour is covered, and its 32 scenarios pass at
   `40b093b` against binaries built for this audit:
   - `tests/features/porcelain/attest.feature`, 11 scenarios. They cover a
     reader with and without `attest-trust`, the key succession, a missing
     chunk, an altered chunk, an untrusted attester, a KMS-held corpus key,
     and a corpus still on a legacy key.
   - `tests/features/porcelain/kms_keys.feature`, 13 scenarios. They cover
     `pub key new`, `pub key succeed`, `--prepare` and `--attach`, each
     refusal, and the legacy warning.
   - `tests/features/plumbing/mldsa.feature`, 8 scenarios, for `pub-sign`.
6. **Section 9.3, the versioned interface.** For the plumbing commands,
   carried forward from 0.5.1, finding 6. This release's changes to the
   interface are recorded correctly. The three `changed` rows cover new
   identifiers and the key file's format, the legacy-key warning, and the
   `legacy` and `unattested` signature status in `pub read` and `pub
   bundle`. The new commands and flags are `added`. The README's "What a
   release promises" (`README.md:527-542`) names `.publet/config`, which
   holds the new `attest-trust` and `key-ref`. It does not name two things
   this release makes part of the interface. One is `.publet/signing.key`,
   whose format changed. The other is the JSON request `pub sign --prepare`
   prints (`porcelain/src/sign.rs:838`), which the release engine reads.
7. **Section 4.1, entry points without a fuzz target.**
   `publet_net::wire::unpack`, `ProseClaim::from_object` and the
   `published.json` list are carried forward from 0.5.1, finding 7. This
   release adds a new reader of outside input,
   `publet_graph::attest::Attested::read`
   (`crates/publet-graph/src/attest.rs:156`). `pub read` and `pub bundle`
   call it on the attestation index and chunks a corpus commits. Each chunk
   goes through `Object::parse` and `verify`, which are fuzzed. Its own
   checks of fields, counts, order and digest lengths have no target. The
   other new inputs are covered:
   - The `--request` file of `pub sign --attach` and `pub corpus attest
     --attach` is read by pubsign's `SignRequest::from_json`. pubsign fuzzes
     it (`request_json`, per pubsign's 0.1.1 audit).
   - `signature_verify` fuzzes only `SigAlg::Ed25519`. The ML-DSA-87 branch
     of `publet_core::verify` hands the bytes to pubsign's
     `Algorithm::verify`, which pubsign fuzzes (`verify`).
8. **Section 7, `SECURITY.md`.** Its list of fuzzed parts does not name the
   `defines_parse` target. Carried forward from 0.5.1, finding 8. In this
   release, two more parts of the list no longer match the fuzzing. It says
   "signature checking" is fuzzed (`SECURITY.md:67`), which in this
   repository is true of Ed25519 only, as finding 7 says. It also names
   `publet_net::wire::unpack` as the one unfuzzed reader, and does not name
   the attestation reader.
9. **Section 10.1, writing.**
   - Several README paragraphs join two ideas with a semicolon, for example
     `README.md:324`, `README.md:355` and `README.md:372`. This release adds
     one at `README.md:510` ("(`unattested` otherwise); with it unset they
     still count it"). The semicolons in table cells (`README.md:28-33`) and
     in the command list's comments separate list items, and are not a gap.
   - Three places cite Section 18.8 for attestation and its cutoff:
     `porcelain/src/attest.rs:1`, the text `pub read` prints
     (`porcelain/src/read.rs:228`, "counts until the Section 18.8 cutoff"),
     and `porcelain/src/sign.rs:973`. The rule and its date are in Section 15
     (`design/spec/specification.md:3140-3173`). Section 18.8 is the registry
     row of signature algorithms. The README cites Section 15 correctly
     (`README.md:504`).
   - `porcelain/src/sign.rs:973` says a legacy key "is refused only once
     attestation (Section 18.8) is in place". This release puts attestation
     in place and does not refuse a legacy key. The comment should say what
     the code does and what is planned, separately.

## Worth considering

10. **Section 3.2, property tests.** proptest is not a dev-dependency of
    publet-cli. Carried forward from 0.5.1, finding 9.
11. **SonarCloud does not measure `porcelain/`.** CI's layout is still
    `-Dsonar.sources=crates` (`.github/workflows/ci.yml:98`). The new
    `attest.rs` and the rewritten `sign.rs` count toward no coverage
    gate. Carried forward from 0.5.1, finding 10.
12. **`created` is still a fixed instant in the commands that author
    content**, for example `porcelain/src/policy.rs:45`. Carried forward from
    0.5.1, finding 11 (Sustenaut/publet#128).
13. **The reader's side of the 2027-03-31 cutoff is not in the code.**
    Section 15 says a reader that trusts no attester must, after
    2027-03-31, stop counting a legacy signature. Nothing in `porcelain/` or
    `crates/` reads that date, so after it, `pub read` would still count one
    and say it "counts until the Section 18.8 cutoff". Today that text is
    true. The README describes the cutoff only as what a corpus must do,
    which is accurate. Before the date, the reader's side needs code, or the
    printed text needs to change.
14. **Carried forward from 0.5.1, unchanged:** finding 12.

## Sections met

- **Section 3.1, test vectors:** publet-cli has none of its own. `make
  vectors-check` passes.
- **Section 3.3, oracles:** as 0.5.1 found. In addition, the new KMS
  scenarios use the ML-DSA-87 of Python's `cryptography` as the stand-in KMS,
  an implementation independent of pubsign (`tests/steps/test_attest.py:17`,
  `tests/steps/test_kms.py:2`).
- **Sections 3.4 and 9.7, `// covers:` comments:** optional for a binary.
  There are none in `porcelain/`. The new scenarios were read, and each
  exercises what its name says. Spot-checked: "the corpus moves to an
  ML-DSA-87 key and attests its objects" runs `pub key succeed` and then
  `pub corpus attest`. The KMS attest step runs `pub corpus attest`, `pub
  sign --prepare` and `pub corpus attest --attach` with a signature over the
  request's mu.
- **Section 5.5, README:** the README says what new keys are, how a
  KMS-held key signs through `--prepare` and `--attach`, and what `pub
  corpus attest` and `attest-trust` do. It also says what is not supported
  yet: succeeding a key a KMS already holds.
- **Section 7, supply chain:** `cargo deny`, `cargo vet` and `make
  supply-chain-check` pass. aws-lc-rs and aws-lc-sys, which pubsign brings
  in, are covered by trusting AWS as their publisher.
- **Section 9.2, module docs:** every file in `porcelain/src/` opens with
  `//!` docs. `attest.rs` says what an attestation binds, who signs it, and
  why the reader, not the corpus, chooses whom to trust. `sign.rs` gains
  "Algorithms" and "A key held elsewhere" sections. Every item another
  module relies on is documented. Three items marked `pub(crate)` have no
  docs (`sign::key_path`, `porcelain/src/sign.rs:324`, and `Link`'s two
  fields, `porcelain/src/make_public.rs:545-546`). No other module uses
  them.
- **Section 9.3:** see finding 6.
- **Section 5, publish-check:** pubrules.mk's `publish-check` builds in
  `target/publish-check`.
- **Not applicable to a command-line tool (binary only):** sections 1.1 to
  1.9, 2.1 to 2.7 and 5.4.

## Claims verified

- `pubrel next --package publet-cli` gives 0.6.0.
- `cargo info` finds publet-core 0.2.1 and publet-algorithms 0.2.1 on
  crates.io. It finds none of publet-graph, publet-quantity, publet-eval,
  publet-domain, publet-store, publet-net or publet-cli.
- The 32 scenarios of `attest.feature`, `kms_keys.feature` and
  `mldsa.feature` pass at `40b093b`.
- `pub --help` exits 2, writes nothing to stdout, and lists no `attest`.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p publet-cli --no-deps` | pass |
| `cargo clippy -p publet-cli --all-targets` | pass |
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items`, fresh target directory | 319 undocumented items in `porcelain/`, each used only in its own module (section 9.2) |
| `pub --help` | exit 2, usage on stderr |
| `cargo publish --dry-run --locked -p publet-cli` | fails (finding 1) |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
| `pytest` on `test_attest.py`, `test_kms.py` and `test_mldsa.py`, against the built workspace | 32 passed |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

`prepare` reported 0 undocumented private items for the clippy row. That did
not reproduce in a fresh target directory. That count most likely came from
a build clippy had already checked, which it does not lint again.

## Checks not run

- `make fuzz-smoke` and the full `make functional`: CI runs them on the
  release pull request.
- `cargo test --doc` and the docs.rs build: publet-cli has no library target.
