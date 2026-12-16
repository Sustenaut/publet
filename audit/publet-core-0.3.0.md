---
package: publet-core
version: 0.3.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-16
auditor: rust-crate-quality
commit: 7aebd45be664ed5b2a8c00d65cefb74bb42135b5
last-release: publet-core-v0.2.1
---

# Quality audit: publet-core 0.3.0

Prepared by `pubrules audit prepare` at `40b093b`, against the Rust crate standard named above. publet-core is a library. 0.3.0 is the version to release (`pubrel next --package publet-core`), after `publet-core-v0.2.1`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 19 rules that need judgement were then judged against the code at `40b093b`, by reading `git diff publet-core-v0.2.1..HEAD -- crates/publet-core`, `src/`, `tests/`, `fuzz/`, `testdata/`, the README, SECURITY.md and TESTING.md, and by running the new signing code. This release carries the post-quantum work (publet#144). New signatures are ML-DSA-87, made through pubsign 0.1.1, and new identifiers are SHA-384. Ed25519 and SHA-256 stay for legacy objects. It also carries the `cid_parse` fuzz fix. `object.rs`, `cbor/`, `testdata/` and `tests/` did not change, so for the rules they decide, this report keeps the 0.2.1 audit's verdicts.

The README was judged as it stands in the working tree, after `audit prepare` ran. Its minimum Rust version now reads 1.88, and its Usage line `publet-core = "0.3"`. That README change has to be committed with the release for this verdict to hold.

Two findings block the release. Both are signing docs that still describe Ed25519 only and are false for ML-DSA-87, the default.

## Blocks a release

None. What blocked at `40b093b` was fixed at `7aebd45`: see the first entry under Sections met.

## Falls short of the standard

3. **The `# Errors` of `sign`, `verifying_key` and `attach` are not exact** (section 2.3).
   - `sign` (`src/sig.rs:286`) names "a 32-byte Ed25519 seed". It does not say that ML-DSA-87 refuses an empty purpose with `SigError::Request` ("bad request: purpose is empty", from a run).
   - `verifying_key` (`src/sig.rs:334`) also names an Ed25519 seed. With ML-DSA-87, a seed that aws-lc-rs refuses comes back as `SigError::Request`, through pubsign's `Error::Backend` (`LocalSigner::from_seed`). The section does not mention that.
   - `attach` (`src/sig.rs:475-479`) promises "Fails only if" and lists `Request`, `MalformedKey`, `MalformedSignature` and `BadSignature`. A run gave `SigError::PurposeContainsNul` for a request whose purpose holds a NUL. `pubsign::SignRequest::from_json` accepts such a request, so it can arrive from outside.
4. **Signature checking is not fully fuzzed** (section 4.1; `fuzz/fuzz_targets/signature_verify.rs`). The `signature_verify` target calls `verify` with `SigAlg::Ed25519` only, so it never reaches the ML-DSA-87 branch, which checks every new signature. `attach` checks a signature that a signer elsewhere returns, and has no target. pubsign fuzzes the calls underneath, `Algorithm::verify` and the request JSON, in its own repository, as its 0.1.1 audit records. That does not reach this crate's code on these paths: the purpose check, `signing_message`, the `From<pubsign::Error>` mapping and `attach`'s `message_id` check.
5. **SECURITY.md does not list this release's fuzzing find** (section 7.1; `SECURITY.md:70-81`, which `crates/publet-core/SECURITY.md` links to). It lists the four bugs that fuzzing found before the first crates.io release. It does not list the one fixed here: a spare base32 character after a SHA-384 digest decoded to the same 48 bytes, giving an identifier a second text form (`src/cid.rs:365-372`). The fix's regression test, `a_spare_character_after_the_digest_is_refused`, says the `cid_parse` target found it. A related point falls under RS-FUZZ-01, a checked rule, so it is noted here but not judged. `fuzz/regressions/cid_parse/` holds only `padding-bits`, and `fuzz/regressions/README.md` does not list this find. `make fuzz-smoke` cannot see that an input is missing.

## Worth considering

6. **The central examples name a new object with the legacy hash** (sections 1.1 and 1.4; `src/lib.rs:12`, `src/lib.rs:18`, `README.md:29`, `README.md:35`). `HashAlg` calls `sha2-256` legacy: "nothing new is named by it". The crate's first example and the README's example still build an object and name it `HashAlg::Sha2_256`. Using `HashAlg::DEFAULT` would show what new work does.
7. **`accepted`'s example writes `pubsign::Policy`** (section 2.2; `src/sig.rs:505`). It compiles as a doctest because pubsign is this crate's dependency. A user who has not added pubsign needs `publet_core::pubsign::Policy`, the re-export at `src/lib.rs:203`.
8. **Ed25519 is called verify-only, but it still signs** (section 2; `src/sig.rs:34`). `SigAlg::Ed25519` is documented as "verify-only for new work", but `sign` and `verifying_key` still make Ed25519 signatures and keys. pubsign refuses to sign with Ed25519 (`Error::VerifyOnly`). The only examples on `sign`, `verify` and `verifying_key` use Ed25519. A person should decide whether the doc changes or `sign` refuses Ed25519. Refusing it is a code change.
9. **An empty purpose is treated differently by the two algorithms.** In a run, `sign` accepted an empty purpose with Ed25519 and refused it with ML-DSA-87 (`SigError::Request`). `verify` accepts an empty purpose with both. This is for a person to decide, as it is behaviour, not documentation.
10. **Which Ed25519 acceptance rule `verify` applies.** Carried forward from 0.2.0, finding 5 (0.1.4's finding 7), and now concrete. `verify` uses ed25519-dalek's `verify` (`src/sig.rs:271`), and pubsign's `Algorithm::Ed25519.verify` uses `verify_strict` (pubsign 0.1.1, `src/registry.rs:140`). So this crate and pubsign may disagree on the same legacy signature. This was reasoned from the source, and no such signature was tried.
11. **The test vectors cover only the legacy algorithms** (section 3.1). `testdata/identifiers.json` and `signatures.json` hold `sha2-256` and Ed25519 cases only. SHA-384 is checked against FIPS 180-4's digest of "abc" in a unit test (`sha2_384_names_new_objects_and_round_trips`). ML-DSA-87 has no independent vector in this crate, and pubsign tests it against NIST's ACVP cases. Moving the SHA-384 cases into `testdata/` would put them under `make vectors-check`.
12. **No property test of identifiers** (section 3.2). `tests/properties.rs` covers CBOR only. A proptest over random digests, `Cid::from_digest` to text and back for both algorithms, would cover the invariant that this release's fuzz find broke.
13. **Section 4, parsing cost at the limit.** Carried forward from 0.2.1, finding 1: `cbor::decode` builds a tree of `Value`s before anything else checks the object, so a hostile 1 MiB object may take tens of MB to decode (reasoned, not measured).
14. **Section 2.1, `Cid::from_digest`'s example unwraps** (`src/cid.rs:187`). Carried forward from 0.2.1, finding 2. It returns an `Option`, and `?` would need `.ok_or(...)`, so the unwrap may be the clearer choice.
15. **Section 10, writing.** Semicolons join two ideas at `src/cid.rs:150` and `src/lib.rs:126`. Carried forward from 0.2.0, finding 4, where they were at `src/cid.rs:113` and `src/lib.rs:122`.
16. **Carried forward from 0.2.1, finding 3, unchanged:** 0.2.0's findings 2 (fuzzing near the size limit) and 6 (where signatures are verified outside this crate, not looked at again), and from its finding 5, 0.1.4's findings 8 (the hand-encoded `testdata/canonical.json`) and 9 (`SECURITY.md`'s "on every change").

## Sections met

- **Fixed before release, at `7aebd45` (were findings 1 and 2, blocking):** `sign`'s doc said the same key, purpose and target always give the same signature; it now says ML-DSA-87 signing is hedged (FIPS 204), so two signatures differ and are compared by verifying, and that only Ed25519 is deterministic (`src/sig.rs`). The "this crate needs no RNG" comments above the examples now say a real seed comes from a random source (`src/lib.rs:85`, `src/sig.rs`). `verify`'s `# Errors` now gives each algorithm's lengths: 2,592-byte keys and 4,627-byte signatures for ML-DSA-87, 32 and 64 for Ed25519. The README gives Rust 1.88 and `publet-core = "0.3"`. The `cid_parse` input from finding 5 is now kept as `fuzz/regressions/cid_parse/spare-character` and listed in `fuzz/regressions/README.md`; finding 5's SECURITY.md point stands. `cargo test --doc -p publet-core` passes at `7aebd45`.
- **The machine's §1.6 findings were wrong, as in 0.2.0 and 0.2.1.** It said the `minicbor` and `serde_cbor` rows give no version, and that the `ciborium` row says 4.1. Read at `src/lib.rs:153-157`, the rows name ciborium 0.2.2, minicbor 2.3.0, dcbor 0.25.2, serde_cbor 0.11.2 and cid 0.11.3. `Cargo.lock` has ciborium 0.2.2. `cargo info` now shows minicbor 2.3.1 and cid 0.11.4. The rows say which version each claim was checked at, so they stay true. The claims were not run again, because the rows did not change.
- **Section 1.1, what the crate is for:** one sentence (`src/lib.rs:2-4`), then a runnable example of its central use. Finding 6 is about which hash that example uses.
- **Section 1.2, Overview:** it states the two invariants and links each main item. That now includes `SigAlg::DEFAULT`, `prepare`, `attach` and `accepted`, and it says what each new item is for (`src/lib.rs:28-55`).
- **Section 1.3, map:** `src/lib.rs:57-70` links every later section and the four longer documents.
- **Section 1.4, Examples:** three `## Example:` blocks. They show a signature refused for another purpose, non-canonical bytes refused by rule, and a malformed identifier refused.
- **Section 1.5, Why this crate?:** unchanged and concrete. This release's switch to SHA-384 is the "new name rather than a flag day" that the section describes.
- **Section 1.6, Related crates:** each row gives the version checked and why this crate does not use it. The paragraph on what the crate builds on now names pubsign, for ML-DSA-87 through aws-lc-rs. pubsign 0.1.1's `Cargo.toml` depends on aws-lc-rs.
- **Section 1.8, MSRV:** 1.88, pubsign's (`rust-version = "1.88"` in pubsign 0.1.1). It rose from 1.85 in a release that bumps the minor version, as the policy allows.
- **Section 2.2, hidden setup:** `object.rs` is unchanged, and its hidden `AUTHOR` constants are as 0.2.0 judged. The new examples hide only the `Ok` line. Finding 7 is about a crate path in one of them.
- **Section 2.3, `# Errors`, apart from findings 2 and 3:** `prepare`'s and `accepted`'s are worded as promises, and both are exact. `signing_message`'s is exact.
- **Section 2.4, `# Panics`:** nothing outside tests can panic. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`, and the new code returns errors throughout.
- **Section 2.5, domain sections:** none applies. Nothing traverses or proves. ML-DSA-87's signatures vary between calls, not between platforms.
- **Section 2.7, word size:** unchanged since 0.2.1. `decode_with_limit`'s `limit` bounds this machine's memory. The new functions take byte slices and read no size from the wire.
- **Section 3.1, independent sources:** `testdata/` is unchanged. RFC 8032 keys are checked against Python's `cryptography` package, and SHA-256 and base32 against Python's standard library. Each case names its source. Finding 11 is about coverage of the new algorithms.
- **Section 3.2, property tests:** proptest checks CBOR round trips, uniqueness of encodings, mutations and agreement with `ciborium`, as before. Finding 12 suggests one for identifiers.
- **Section 3.3, oracle:** `ciborium` is a dev-dependency only and is compared in `tests/properties.rs`. ML-DSA-87 is pubsign's, which compares itself with RustCrypto's `ml-dsa`.
- **Section 3.4, `// covers:`:** the six new claims were read, and each test exercises what it names: `sha2_384_names_new_objects_and_round_trips`, `a_spare_character_after_the_digest_is_refused`, `mldsa87_signs_and_verifies_for_its_purpose_only`, `a_prepared_request_is_pubsigns_json_and_attaches_only_its_target` and `legacy_ed25519_counts_only_when_attested`.
- **Section 4.1, apart from finding 4:** `decode` and `decode_with_limit` are reached by `cbor_decode`. `Object::parse` and `Unverified::verify` are reached by `object_parse`, and `Cid`'s parser by `cid_parse`. `verifying_key` and `prepare` take a seed or key held on this machine, not outside input.
- **Section 5.5, README:** a Documentation link that says what the docs cover, Usage (`publet-core = "0.3"`), one example, the minimum Rust version (1.88, as in `rust-version`) and Security. This is the working tree's text. Finding 6 is about its example's hash.
- **Section 7.1, apart from finding 5:** private reporting through the Security tab, and what is checked and when, matching `.github/workflows/ci.yml`.
- **Section 10.1, apart from finding 15:** the new prose is plain and joins no ideas with semicolons. Nothing planned is described as done.
- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not. `SigError` gains `Request` and `NotAccepted`.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Claims verified

These were run for this audit, from a scratch crate outside the repository that depends on publet-core by path:

- `sign(SigAlg::MlDsa87, …)` twice with the same seed, purpose and bytes gives different signatures. With `SigAlg::Ed25519` the two are the same.
- `verify(SigAlg::MlDsa87, …)` gives `MalformedKey` for a 32-byte key and `MalformedSignature` for a 64-byte signature.
- `sign(SigAlg::MlDsa87, …)` gives `MalformedSecretKey` for a 31-byte seed, and `Request` for an empty purpose. Ed25519 signs an empty purpose.
- `attach` gives `PurposeContainsNul` for a request whose purpose holds a NUL, and `SignRequest::from_json` accepts such a request.

These were checked with `cargo info`:

- ciborium 0.2.2, minicbor 2.3.1, dcbor 0.25.2, serde_cbor 0.11.2, cid 0.11.4 and pubsign 0.1.1 are the current versions. `Cargo.lock` has pubsign 0.1.1.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 59 items, 47 functions, 65 hidden setup line(s) |
| `cargo doc -p publet-core --no-deps` | pass |
| `cargo clippy -p publet-core --all-targets` | pass |
| `cargo test --doc -p publet-core` | pass (60 doctests) |
| `cargo test --doc -p publet-core`, again after the README edit | pass (60 doctests) |
| scratch crate running `sign`, `verify`, `attach` (see Claims verified) | as recorded there |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-core` | pass |
| `cargo +1.88 check --locked -p publet-core` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **The Related crates claims:** the 0.1.4 audit ran them, and the rows have not changed since.
- **The docs.rs build, after the README edit:** `audit prepare` ran it before the edit. The README is not part of the rendered docs, and its example still passes as a doctest.
