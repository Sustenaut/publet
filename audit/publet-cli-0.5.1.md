---
package: publet-cli
version: 0.5.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-10
auditor: rust-crate-quality
commit: 65e47ee4e68868be9da9cd6ac4592eba9fd00b05
last-release: v0.5.0
---

# Quality audit: publet-cli 0.5.1

This report audits publet-cli against the Rust crate standard named above.
publet-cli is a command-line tool (binary only), so section 9 applies. It is
installed from git, or as the static `pub` attached to each release, and is
not on crates.io, so this release has no `cargo publish`. The changes since
v0.5.0 that reach users:

- #138: a corpus fills its store from its committed `objects/` before every
  corpus command, checking each file against the identifier it is named by,
  and `pub corpus import` runs that step on its own.
- #140: `pub make-public RECORD` and `pub make-public --verify [--json]`,
  which publish one signed record once every record it links to is
  published, with a signed `published` annotation, and check a project's
  list of published records from the checkout alone.
- #136 and #139: serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659) and
  curve25519-dalek 5.1.0 (RUSTSEC-2026-0620), and the yanked serde and
  pin-project-lite replaced; the interim simd-only build setting and the
  advisory ignores are gone.

They are recorded as two `added` rows and one `security` row, which
`pubrel next --package publet-cli` gives as 0.5.1.

The auditor wrote #140, so its review of `pub make-public` is not
independent. A second reader of `porcelain/src/make_public.rs`, above all of
`verify` and the link rule, would add something this report cannot.

## Blocks a release

None. The machine's two blocking findings are dealt with below: RS-PKG-01 is
reclassified as finding 1, as in the 0.2.2 to 0.5.0 audits, and `make
vectors-check` failed only because the audit's fresh clone had no `.venv`
(no `cryptography` module); after `make venv` it passes.

## Falls short of the standard

1. **RS-PKG-01, packaging (reclassified from "Blocks a release").** `cargo
   publish --dry-run --locked -p publet-cli` fails, because publet-cli depends
   by path on crates that are not on crates.io. It is never published there,
   so this cannot break a publish. Carried forward from 0.5.0, finding 1,
   including the decision it asks of a person: `publish = false` with an
   exception in `pubrules.json`, or publishing the workspace crates.
2. **Section 5.1 and section 9, metadata (`porcelain/Cargo.toml`).** No
   `documentation`, `keywords`, `categories` or `include`. Carried forward
   from 0.5.0, finding 2.
3. **Section 9.1, README: "Why this tool", "Related tools", installation and
   Minimum Rust version.** Carried forward from 0.5.0, finding 3. The README
   names both new commands in its command list (`README.md:200-201`) and has
   a paragraph on making a record public.
4. **Section 9.5, usage text.** `pub --help` prints to stderr and exits 2.
   Carried forward from 0.5.0, finding 4. `pub make-public` with no
   arguments prints its own usage and exits 2, which is right for a usage
   error.
5. **Section 9.4, end-to-end tests.** No scenario runs `pub sync`, `pub
   witness`, `pub document` or `pub --help`. Carried forward from 0.5.0,
   finding 5. The new behaviour is covered:
   `tests/features/porcelain/make_public.feature` has 23 scenarios (32 test
   cases with its outlines), among them a `retracts` relation published like
   any other record, each refusal's exit code (1, 2, 66, 77, 78) and each
   check `--verify` makes; `corpus.feature` shows `pub corpus import` filling
   an empty store and then adding nothing.
6. **Section 9.3, the versioned interface, for the plumbing commands.**
   Carried forward from 0.5.0, finding 6. For the new command, the interface
   is its flags, its exit codes, the `pub.make-public/1` JSON `--verify
   --json` prints for scripts, the `publet.published/1` list and the
   `publishing` block of `pubrules.json` (version 1). The README and the
   module docs of `make_public.rs` name them; they are new, so `added` is the
   right category.
7. **Section 4.1, entry points without a fuzz target.**
   `publet_net::wire::unpack` and `ProseClaim::from_object` are carried
   forward from 0.5.0, finding 7. `pub make-public --verify` runs in CI on a
   pull request, so the list (`published.json`) and the carried objects come
   from whoever opened it. The objects go through `Object::parse` and
   `verify`, which are fuzzed (`object_parse`, `signature_verify`); the list
   is read with serde_json and checked field by field, with no target of its
   own.
8. **Section 7, `SECURITY.md`.** Its list of fuzzed parts does not name the
   `defines_parse` target. Carried forward from 0.5.0, finding 8.

## Worth considering

9. **Section 3.2, property tests.** proptest is not a dev-dependency of
   publet-cli. Carried forward from 0.5.0, finding 9.
10. **SonarCloud does not measure `porcelain/`.** Its `sonar.sources` is
    `crates`, so `make_public.rs` and `corpus.rs` count toward no coverage
    gate. `make coverage` puts `make_public.rs` at 86.8% of lines, from the
    Gherkin suite's runs of the binary.
11. **`created` is still a fixed instant in the commands that author
    content.** Carried forward from 0.5.0, finding 10
    (Sustenaut/publet#128).
12. **Carried forward from 0.5.0, unchanged:** findings 11 and 12.

## Sections met

- **Section 3.1, test vectors:** publet-cli has none of its own. `make
  vectors-check` passes.
- **Section 3.3, oracles:** as 0.5.0 found.
- **Sections 3.4 and 9.7, `// covers:` comments:** optional for a binary.
  The new scenarios were read, and each exercises what its name says.
- **Section 5.5, README:** the README says what `pub make-public` publishes,
  which links block it (a claim's `data` blob does, its `medium` does not),
  how blobs are named in a public tenant, and what `--verify` checks.
- **Section 7, supply chain:** `cargo deny` passes without the advisory
  ignores #136 added; `cargo vet` passes; SUPPLY-CHAIN.md is current.
- **Section 9.2, module docs:** `make_public.rs` opens with what it does,
  the link table and why each row blocks or not; `corpus.rs`'s import step
  is documented where it runs.
- **Section 9.3:** see finding 6.
- **Not applicable to a command-line tool (binary only):** sections 1.1 to
  1.9, 2.1 to 2.7 and 5.4.

## Claims verified

- `pubrel next --package publet-cli` gives 0.5.1.
- `make check` passed on #140's head (e457bdd), with 594 scenarios and 30
  script tests, and every CI job passed on it, SonarCloud included.
- `make vectors-check` passes at 65e47ee once `.venv` is built.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p publet-cli --no-deps` | pass |
| `cargo clippy -p publet-cli --all-targets` | pass |
| `cargo clippy -p publet-cli -- -W clippy::missing_docs_in_private_items` | 0 undocumented private item(s) |
| `pub --help` | exit 2 |
| `cargo publish --dry-run --locked -p publet-cli` | fails (finding 1) |
| `cargo +1.98 check --locked -p publet-cli` (MSRV) | pass |
| `make vectors-check` (whole repository) | pass, after `make venv` |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- `make fuzz-smoke`: CI runs it on the release pull request.
- `cargo test --doc` and the docs.rs build: publet-cli has no library target.
