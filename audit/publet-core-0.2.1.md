---
package: publet-core
version: 0.2.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-10
auditor: rust-crate-quality
commit: 65e47ee4e68868be9da9cd6ac4592eba9fd00b05
last-release: publet-core-v0.2.0
---

# Quality audit: publet-core 0.2.1

The crate's code is unchanged since publet-core-v0.2.0. The one change users
see is a link: the crate docs (`src/lib.rs:26`) and the README name the
specification at its new path, `design/spec/specification.md`. The rest of
the diff is the generated `CHANGELOG.md`, `SUPPLY-CHAIN.md` (curve25519-dalek
5.1.0, covered by a delta audit from 5.0.0) and `TESTING.md`. So the rules
that need judgement were judged by reading that diff, and by relying on the
0.2.0 audit for anything it does not touch. The standard is newer than the
one 0.2.0 was audited against, so its new rule, section 2.7, was judged in
full.

The version is 0.2.1 because the link is recorded as `fixed`; the other rows
are `internal`.

## Blocks a release

None.

## Falls short of the standard

None.

## Worth considering

1. **Section 4, parsing cost at the limit.** Carried forward from 0.2.0,
   finding 1: `cbor::decode` builds a tree of `Value`s before anything else
   checks the object, so a hostile 1 MiB object may take tens of MB to
   decode (reasoned, not measured).
2. **Section 2, `Cid::from_digest`'s example (`src/cid.rs:150`) unwraps.** It
   returns an `Option`, and `?` would need `.ok_or(...)`, so the unwrap may be
   the clearer choice. Unchanged since 0.1.4.
3. **Carried forward from 0.2.0, unchanged:** findings 2, 4, 5 and 6.

## Sections met

- **The machine's section 1.6 findings were wrong, as in 0.2.0.** It said the
  `minicbor` and `serde_cbor` rows give no version and the `ciborium` row
  says 4.1. Read at `src/lib.rs:149-153`, the rows name ciborium 0.2.2,
  minicbor 2.3.0, dcbor 0.25.2, serde_cbor 0.11.2 and cid 0.11.3, and
  `Cargo.lock` has ciborium 0.2.2.
- **Section 1, crate documentation:** unchanged since 0.2.0 apart from the
  link, which now resolves: `design/spec/specification.md` is the
  specification's path on main.
- **Section 2.7, values from someone else do not depend on the word size
  (new in this standard).** The only `usize` in a public signature that
  touches outside input is `decode_with_limit`'s `limit`, which the caller
  gives, not the peer: it bounds this machine's memory, which is what
  `usize` is for. The sizes the decoder reads from the wire are compared
  against it, and 1 MiB fits a 32-bit `usize`.
- **Section 2, items:** hidden setup, `# Errors`, `# Panics` and domain
  sections are unchanged since 0.2.0.
- **Section 3, tests:** the vector sources and the `ciborium` oracle are
  unchanged; `cargo test -p publet-core` passes 94 tests.
- **Section 4.1, untrusted input:** `decode` and `decode_with_limit` are
  reached by `cbor_decode`, `Object::parse` and `Unverified::verify` by
  `object_parse`, and `verify` by `signature_verify`. `verifying_key` takes
  a secret seed held on this machine, not outside input, so it needs no
  target.
- **Section 5.5, README:** its sections are Documentation, Usage, Example,
  Minimum Rust version and Security, and its only change is the link.
- **Section 7, `SECURITY.md`:** unchanged since 0.2.0 as far as this crate
  is concerned; `make deny` and `make vet` pass.
- **Section 10, writing:** the changed lines are a link.
- **Not applicable to a library:** section 9.

## Claims verified

- `git diff publet-core-v0.2.0 HEAD -- crates/publet-core/src` is the link at
  `src/lib.rs:26`.
- `pubrel next --package publet-core` gives 0.2.1.
- `Cargo.lock` has ciborium 0.2.2.

## Checks run

| Check | Result |
|---|---|
| `cargo doc -p publet-core --no-deps` | pass, by `pubrules audit prepare` |
| `cargo clippy -p publet-core --all-targets` | pass, by `pubrules audit prepare` |
| `cargo test -p publet-core` | pass, 94 tests |
| `cargo test --doc -p publet-core` | pass, 53 doctests |
| docs.rs build of the packaged crate on nightly, with docs.rs's flags | pass, no warnings, by `pubrules audit prepare` |
| `cargo publish --dry-run --locked -p publet-core` | pass, by `pubrules audit prepare` |
| `cargo +1.85 check --locked -p publet-core` (MSRV) | pass, by `pubrules audit prepare` |
| `make doc-coverage-check`, `make vectors-check`, `make supply-chain-check`, `make deny`, `make vet` | pass, by `pubrules audit prepare` |

## Checks not run

- `make fuzz-smoke` and `make functional` by this report: CI runs them on the
  release pull request.
- The Related crates claims, which the 0.1.4 audit ran. The versions named
  have not changed.
