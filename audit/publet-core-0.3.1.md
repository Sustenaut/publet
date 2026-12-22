---
package: publet-core
version: 0.3.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-19
auditor: rust-crate-quality
commit: 5326704ab2717cef73dbc57b944c918db9a054a4
last-release: publet-core-v0.3.0
---

# Quality audit: publet-core 0.3.1



Prepared by `pubrules audit prepare` at `da69b1a`, against the Rust crate standard named above. publet-core is a library. 0.3.1 is the version to release (`pubrel next --package publet-core`), after `publet-core-v0.3.0`.

Every rule a machine can decide was decided by `pubrules audit prepare`. The 19 rules that need judgement were then judged against the code at `da69b1a`. That meant reading `git diff publet-core-v0.3.0..HEAD -- crates/publet-core` and the crate's `src/`, `tests/`, `fuzz/`, README, SECURITY.md and TESTING.md, and running the changed signing code. This report was written for 0.4.0 and judged at `e48cde4`.

Judged again for 0.3.1 after `a0f096e`. That commit makes `sign` sign Ed25519 again, exactly as 0.3.0 did, an empty purpose included. It removes the two `changed` rows. Every verdict that depends on `sign`'s behaviour or docs was judged again at `a0f096e`, and each says so: §1.2, §1.4, §2.2, §2.3, §2.4, §2.5, §2.7, §3.1, §3.2, §3.3, §3.4, §4.1, §5.5, §7.1, §10.1, and the version (see Sections met). §9.3, a tool's versioned interface, is for binary-only crates and does not apply.

What 0.3.1 changes, all in `src/sig.rs`:

- **Added:** `sign_legacy_ed25519`, re-exported from `lib.rs`. It makes the legacy signatures still needed: a legacy key's rotation signature (Section 10.5), a corpus still on an Ed25519 key, and the RFC 8032 test vectors. It refuses an empty purpose, as ML-DSA-87 signing does.
- **Security:** `verify` checks Ed25519 with ed25519-dalek's `verify_strict`, as pubsign does.
- **Unchanged:** `sign`. For Ed25519 it gives the same result as 0.3.0 for every input tried: 24 cases, compared with publet-core 0.3.0 from crates.io (see Claims verified). Its docs now point to `sign_legacy_ed25519`, and say that `sign` refuses Ed25519 from 0.4.0. That refusal, which the 0.3.0 audit's finding 8 asked for, is put off to 0.4.0.
- **Internal:** the `# Errors` sections of `sign`, `verify`, `verifying_key` and `attach` say which error comes first, the signature fuzz target covers ML-DSA-87 and `attach`, and SECURITY.md lists the `cid_parse` find.

The release is 0.3.1 because it adds an API and fixes a security weakness, and breaks no caller. A new function breaks nothing. The stricter `verify` refuses only signatures that a small-order key or a non-canonical `R` lets through. An honest signer does not make those, and all 296 Ed25519 signatures in this repository's corpus pass it. At `0.y.z` a compatible change bumps `z`. cargo-semver-checks against `publet-core-v0.3.0` passes at both the minor and the patch level, with nothing flagged.

Nothing blocks the release. When judged for 0.4.0, findings 1 and 2 blocked. Finding 1 is fixed and still holds at 0.3.1: each test's `// covers:` names the function it calls. Finding 2 no longer applies: the README gives `publet-core = "0.3"`, which is right for 0.3.1 (see Sections met). Nothing falls short: findings 3 to 7, and finding 18, new for 0.3.1 (`sign_legacy_ed25519`'s `# Errors` did not say which error comes first), fell short when judged and are fixed. Ten findings are worth considering, 8 to 17. The fix for finding 18 touched only `sig.rs`'s doc comments, and was read again before `--rescope` recorded the tree. Every rule it names was judged again: §2.2, §2.3, §2.4, §2.5, §2.7, §3.2, §3.4, §4.1, §5.5 and §10.1, with §1.2, §1.4, §3.1, §3.3 and §7.1 as well. This file should be committed with the release's changes.

## Blocks a release

None. Findings 1 and 2 blocked when judged for 0.4.0. Finding 1 is fixed, and finding 2 does not apply to 0.3.1: see Sections met.

## Falls short of the standard

None open. Findings 3 to 7, and finding 18 (new for 0.3.1), fell short when judged and are fixed before release: see Sections met.

## Worth considering

8. **The Overview does not name `sign_legacy_ed25519`** (section 1.2; `src/lib.rs:50-52`). Judged again for 0.3.1 after `a0f096e`. The Overview says that `sign`, `verify` and `verifying_key` cover "ML-DSA-87 for new work … and legacy Ed25519, which still verifies". At 0.3.1 that is true: `sign` still makes Ed25519 signatures. A reader learns only from `sign`'s item docs that new code should make a legacy signature with `sign_legacy_ed25519`, and that `sign` will refuse Ed25519 from 0.4.0. Two sentences would close the gap: "A legacy Ed25519 signature that must still be made is made with [`sign_legacy_ed25519`]. [`sign`] will refuse Ed25519 from 0.4.0."
9. **The `verify_strict` change row's count is checked outside the repository.** The `security` row says that "all 3,485 legacy signatures in the committed corpora pass it", and the generated CHANGELOG (`_documentation::changelog`) will carry that. The tool that counted them is not in the repository, and the row does not say which corpora. For this audit, a scratch program read this repository's `corpus/objects`: 646 objects, 296 Ed25519 `sig` objects, and every one passes both `verify_strict` (through `publet_core::verify`) and ed25519-dalek's `verify`. The other 3,189 were not checked here, so for this audit that part is unverified. Naming the corpora, or the command that counted them, would let a reader check it.
10. **Section 10, writing.** Judged again for 0.3.1 after `a0f096e`. `sign`'s new paragraph (`src/sig.rs:296-300`) has two problems:
    - A semicolon joins two ideas: "…so that no caller on `^0.3` breaks; make one with [`sign_legacy_ed25519`] instead…".
    - "From 0.4.0, once the release corpora sign with ML-DSA-87, `sign` refuses Ed25519" puts a planned change in the present tense. `sign_legacy_ed25519`'s summary puts the same plan as "which [`sign`] will refuse from 0.4.0", and so does the `added` change row. "will refuse" would mark it as planned here too.

    The semicolon at `src/sig.rs:292-294` that the 0.4.0 judgment named is gone. Carried forward from 0.3.0, finding 15: semicolons do the same at `src/cid.rs:150` and `src/lib.rs:126`. The machine's `src/sig.rs:222` hit is a list of each algorithm's lengths and reads well as it is.
11. **The central examples name a new object with the legacy hash** (sections 1.1 and 1.4; `src/lib.rs:12`, `src/lib.rs:18`, `README.md:29`, `README.md:35`). Carried forward from 0.3.0, finding 6, unchanged.
12. **`accepted`'s example writes `pubsign::Policy`** (section 2.2; `src/sig.rs:599`). Carried forward from 0.3.0, finding 7, unchanged. A user who has not added pubsign needs `publet_core::pubsign::Policy`.
13. **The test vectors cover only the legacy algorithms** (section 3.1). Carried forward from 0.3.0, finding 11. `testdata/signatures.json` is run through `sign_legacy_ed25519`. `sign` makes the same Ed25519 signatures at 0.3.1, which `sign_still_makes_the_legacy_signers_ed25519_signature` checks. Neither ML-DSA-87 nor SHA-384 has a case in `testdata/`.
14. **No property test of identifiers** (section 3.2). Carried forward from 0.3.0, finding 12.
15. **Section 4, parsing cost at the limit.** Carried forward from 0.3.0, finding 13. `cbor::decode` builds a tree of `Value`s before anything checks the object (reasoned, not measured).
16. **Section 2.1, `Cid::from_digest`'s example unwraps** (`src/cid.rs:187`). Carried forward from 0.3.0, finding 14. It returns an `Option`, so the unwrap may be the clearer choice.
17. **Carried forward from 0.3.0, finding 16, unchanged.** That includes 0.2.0's findings 2 (fuzzing near the size limit) and 6 (where signatures are verified outside this crate), and 0.1.4's findings 8 (the hand-encoded `testdata/canonical.json`) and 9 (`SECURITY.md`'s "on every change").

## Judged rules

<!-- rule 1.1 review -->
### §1.1 One sentence on what the crate is for

Verdict: Met, apart from finding 11. One sentence (`src/lib.rs:2-4`), then a runnable example of the crate's central use, which is unchanged since 0.3.0.

The standard, section 1. Crate documentation, in `lib.rs`: **One sentence on what the crate is for**, then a runnable example of its central use.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 1.2 review -->
### §1.2 Overview

Verdict: Met, apart from finding 8. It states the two invariants and links each main item. Judged again for 0.3.1 after `a0f096e`. Its sentence on signatures is true at 0.3.1: `sign` makes ML-DSA-87 signatures and, as in 0.3.0, Ed25519 ones. `verify` and `verifying_key` serve both algorithms.

The standard, section 1. Crate documentation, in `lib.rs`: **Overview:** the main types and functions, each linked, and the invariants they keep. A table works well for a crate of modules.

What the machine found:
- `crates/publet-core/src/lib.rs:28`: the Overview section
<!-- /rule -->

<!-- rule 1.3 review -->
### §1.3 A map of the rest of the page

Verdict: Met. `src/lib.rs:57-70` links every later section and the four longer documents. The page's sections did not change.

The standard, section 1. Crate documentation, in `lib.rs`: **A map of the rest of the page**, with links to its sections.

What the machine found:
- `crates/publet-core/src/lib.rs:59`: 5 line(s) link to sections of the page before Examples: does the map cover the page?
<!-- /rule -->

<!-- rule 1.4 review -->
### §1.4 Examples

Verdict: Met. There are three `## Example:` blocks: a signature refused for another purpose, non-canonical bytes refused by rule, and a malformed identifier refused. Judged again for 0.3.1 after `a0f096e`. The signing example uses `SigAlg::DEFAULT`, ML-DSA-87, so whether `sign` makes or refuses Ed25519 does not touch it. It passes as a doctest. Finding 11 is about the hash that the first example uses.

The standard, section 1. Crate documentation, in `lib.rs`: **Examples:** a cookbook of `## Example: <what it does>` blocks. They show edge cases and failures, not only the happy path: a rejected input, a boundary, a cycle, saturation.

What the machine found:
- `crates/publet-core/src/lib.rs:72`: the Examples section
<!-- /rule -->

<!-- rule 1.5 review -->
### §1.5 Why this crate?

Verdict: Met. This section is unchanged and concrete. It shows the padded integer that `ciborium` and `minicbor` decode to the canonical value, and explains why Section 4.1 refuses it.

The standard, section 1. Crate documentation, in `lib.rs`: **Why this crate?** What it does that a general-purpose crate would get wrong for this use. Say why, concretely.

What the machine found:
- `crates/publet-core/src/lib.rs:122`: the Why this crate? section
<!-- /rule -->

<!-- rule 1.6 review -->
### §1.6 Related crates

Verdict: Met. The machine's §1.6 findings are wrong, as they were in 0.2.0, 0.2.1 and 0.3.0. Read at `src/lib.rs:153-157`, the rows name ciborium 0.2.2, minicbor 2.3.0, dcbor 0.25.2, serde_cbor 0.11.2 and cid 0.11.3. `cargo info` today gives ciborium 0.2.2, minicbor 2.3.1, dcbor 0.25.2, serde_cbor 0.11.2 and cid 0.11.4, and `Cargo.lock` has ciborium 0.2.2. Each row says which version its claim was checked at, so the rows stay true. The paragraph on what this crate builds on names pubsign (0.1.1 on crates.io and in `Cargo.lock`) and ed25519-dalek for legacy Ed25519 (3.0.0 in both). The rows did not change, so their claims were not run again.

The standard, section 1. Crate documentation, in `lib.rs`: **Related crates:** a table of crates doing similar jobs. Give the version checked and why this crate takes another approach. Every claim rests on a check that was actually run: an input tried, a root compared. A crate adopted rather than reimplemented is named too, as something this one builds on.

What the machine found:
- `crates/publet-core/src/lib.rs:143`: the Related crates section
- `crates/publet-core/src/lib.rs:153`: `ciborium` 4.1; Cargo.lock: 0.2.2; crates.io: 0.2.2: is the claim checked by a run?
- `crates/publet-core/src/lib.rs:154`: `minicbor` (no version); not a dependency; crates.io: 2.3.1: is the claim checked by a run?
- `crates/publet-core/src/lib.rs:155`: `dcbor` 4.2.1; not a dependency; crates.io: 0.25.2: is the claim checked by a run?
- `crates/publet-core/src/lib.rs:156`: `serde_cbor` (no version); not a dependency; crates.io: 0.11.2: is the claim checked by a run?
- `crates/publet-core/src/lib.rs:157`: `cid` 4.2; not a dependency; crates.io: 0.11.4: is the claim checked by a run?
<!-- /rule -->

<!-- rule 2.2 review -->
### §2.2 Hidden setup lines (`# let ...`) are used sparingly

Verdict: Met, apart from finding 12. `object.rs` is unchanged, and its hidden `AUTHOR` constants are as 0.2.0 judged them. Judged again for 0.3.1 after `a0f096e`. The new and changed examples (`verify`, `sign`, `sign_legacy_ed25519`) hide only the `Ok` line. Every name in them comes from a visible `use`. `sign`'s example now imports `SigError` for its empty-purpose line, and `sign_legacy_ed25519`'s imports `SigAlg` and `sign` for its comparison with `sign`.

The standard, section 2. Item documentation: Hidden setup lines (`# let ...`) are used sparingly. A reader must be able to tell where every name in a visible example comes from.

What the machine found:
- `crates/publet-core/src/object.rs:143`: `Object::parse`'s example hides 1 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:233`: `Object::builder`'s example hides 1 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:261`: `Object::protocol`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:281`: `Object::kind`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:304`: `Object::created`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:324`: `Object::author`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:344`: `Object::body`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:367`: `Object::prev`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:393`: `Object::basis`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:414`: `Object::ext`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:435`: `Object::bytes`'s example hides 6 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:471`: `Unverified::verify`'s example hides 1 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:505`: `Unverified::peek`'s example hides 1 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:531`: `Verified::object`'s example hides 1 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- `crates/publet-core/src/object.rs:549`: `Verified::into_inner`'s example hides 1 setup line(s), from `# const AUTHOR: &str = "pub:sha2-256:4oymiquy7qobjgx36tejs35zeqt24qpem`
- and 5 more examples with hidden setup
<!-- /rule -->

<!-- rule 2.3 review -->
### §2.3 `# Errors`

Verdict: Falls short: finding 18. Findings 3, 4 and 5 fell short at 0.4.0 and are fixed. Judged again for 0.3.1 after `a0f096e`:
- `sign`'s section is exact. For Ed25519 it gives `PurposeContainsNul`, then `MalformedSecretKey`, which is the code's order: a 5-byte seed with a NUL in the purpose gives `PurposeContainsNul`. For Ed25519 an empty purpose is not an error, and the list does not say it is. ML-DSA-87's list is unchanged.
- `sign_legacy_ed25519`'s section says when each error happens, but not which comes first, and its list is not in the code's order: finding 18. The 0.4.0 judgment said the list was in the code's order. It was not.
- `verify`'s, `verifying_key`'s and `attach`'s sections are as fixed after the 0.4.0 judgment. `prepare`'s, `accepted`'s and `signing_message`'s sections are exact, as at 0.3.0.

The standard, section 2. Item documentation: **`# Errors`** says exactly when an error happens. Where that is a promise, it is part of the semver contract, so word it as one: "fails only if...".

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.4 review -->
### §2.4 `# Panics`

Verdict: Met. Nothing outside tests can panic. The workspace denies `unwrap_used`, `expect_used`, `panic` and `indexing_slicing`. Judged again for 0.3.1 after `a0f096e`: `sign`'s restored Ed25519 branch and `sign_legacy_ed25519` both convert the seed with `try_into` and return `MalformedSecretKey` on a wrong length.

The standard, section 2. Item documentation: **`# Panics`** wherever something can panic.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.5 review -->
### §2.5 Domain sections where they matter

Verdict: Met. No domain section applies: nothing traverses or proves. Strict Ed25519 verification gives the same result on every platform. Judged again for 0.3.1 after `a0f096e`: `sign`'s Ed25519 signing is RFC 8032's deterministic signing, the same on every platform.

The standard, section 2. Item documentation: Domain sections where they matter: `# Complexity` for traversals and proofs, `# Platform behavior` when results could differ.

The machine found nothing to check here: read the code and docs.
<!-- /rule -->

<!-- rule 2.7 review -->
### §2.7 Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size

Verdict: Met, unchanged since 0.2.1. `decode_with_limit`'s `limit` bounds this machine's memory. `sign_legacy_ed25519` takes byte slices and reads no size from the wire. Judged again for 0.3.1 after `a0f096e`: `sign`'s signature did not change, and it too takes only byte slices.

The standard, section 2. Item documentation: Types of values that come from someone else (sizes, indexes and lengths read from the wire or a peer) do not depend on the target's word size. Use `u64`, not `usize`, so a 32-bit or `wasm32` machine can check anything a 64-bit one can. Use `usize` only for what indexes this machine's memory.

What the machine found:
- `crates/publet-core/src/cbor/decode.rs:84`: `decode_with_limit` has `usize` in its signature: does the value index this machine's memory, or come from someone else?
<!-- /rule -->

<!-- rule 3.1 review -->
### §3.1 Test vectors from independent sources

Verdict: Met, apart from finding 13. `testdata/` is unchanged. The RFC 8032 keys are checked against Python's `cryptography` package, and SHA-256 and base32 against Python's standard library. Each case names its source. The signature vectors now run through `sign_legacy_ed25519`, which makes the same RFC 8032 signatures as `sign`, and they pass. Judged again for 0.3.1 after `a0f096e`: `sign` still makes Ed25519 signatures, and `sign_still_makes_the_legacy_signers_ed25519_signature` checks that its signature equals `sign_legacy_ed25519`'s.

The standard, section 3. Tests, and showing how each item is tested: **Test vectors from independent sources** live in `testdata/` as JSON: RFCs, other implementations, published test suites. Every case names its source. They are read by `tests/vectors.rs`, and regenerated and compared in CI (`make vectors-check`).

To judge: are the sources really independent?

What the machine found:
- a source: Hand-encoded from the specification; see tools/vectors/generate.py.
- a source: Keys: RFC 8032 Section 7.1, checked against Python's cryptography package, which also made the signatures.
- a source: SHA-256 and RFC 4648 base32 from Python's standard library.
<!-- /rule -->

<!-- rule 3.2 review -->
### §3.2 Property tests

Verdict: Met, apart from finding 14. proptest checks CBOR round trips, the uniqueness of encodings, mutations and agreement with `ciborium`, as before. Judged again for 0.3.1 after `a0f096e`: it changed only unit tests in `src/sig.rs`, and no property test.

The standard, section 3. Tests, and showing how each item is tested: **Property tests** (proptest) cover invariants over many inputs: round-trips, and consistency at random sizes.

What the machine found:
- proptest is a dev-dependency
<!-- /rule -->

<!-- rule 3.3 review -->
### §3.3 Oracles

Verdict: Met. `ciborium` is a dev-dependency only, and `tests/properties.rs` compares its results with this crate's. ML-DSA-87 is pubsign's, and pubsign compares itself with RustCrypto's `ml-dsa`. Judged again for 0.3.1 after `a0f096e`: no dev-dependency changed, and `sign`'s Ed25519 output is compared with the RFC 8032 vectors through `sign_still_makes_the_legacy_signers_ed25519_signature` and `sign_legacy_ed25519`.

The standard, section 3. Tests, and showing how each item is tested: **Oracles:** where an established crate implements the same standard, its results are compared with ours in the tests. It is a dev-dependency only.

What the machine found:
- dev-dependencies: ciborium, proptest, serde_json
<!-- /rule -->

<!-- rule 3.4 review -->
### §3.4 Every test says what it covers

Verdict: Met. At 0.4.0 this blocked a release, as finding 1. Its fix holds at 0.3.1. Judged again for 0.3.1 after `a0f096e`. The tests that claim `sign` or `sign_legacy_ed25519` were read, and each one exercises what its comment names:
- `an_empty_purpose_is_refused_by_ml_dsa_87_and_the_legacy_signer` (`src/sig.rs:752`, `// covers: sign, sign_legacy_ed25519`) calls `sign` with ML-DSA-87 and `sign_legacy_ed25519`, and checks that both refuse an empty purpose with the same error. It also checks that `sign` with Ed25519 still signs for an empty purpose.
- `sign_still_makes_the_legacy_signers_ed25519_signature` (`src/sig.rs:793`, the same claim) checks that `sign` with Ed25519 gives `sign_legacy_ed25519`'s signature, that it refuses a short seed, and that the signature verifies.
- `mldsa87_signs_and_verifies_for_its_purpose_only` (`src/sig.rs:819`) calls `sign` with ML-DSA-87, unchanged.
- `a_signature_this_module_produces_verifies_against_itself`, `sign_rejects_a_malformed_secret_key` and `signatures_match_an_independent_implementation` claim `sign_legacy_ed25519`, which is the only signer they call.
- `verify_refuses_a_small_order_ed25519_key` exercises the strict path. In a run, ed25519-dalek's `verify` accepted its key and signature, the identity point with R = identity and S = 0, for any message. `verify_strict` refused them, and `verify` returns `BadSignature`, as the test asserts. So the test would fail if `verify` went back to the lax check.

`TESTING.md:58-59` lists exactly these tests against `sign` and `sign_legacy_ed25519`, and `make doc-coverage-check` says it is current.

The standard, section 3. Tests, and showing how each item is tested: **Every test says what it covers** with a `// covers: module::item` comment. A test claims only items in its own module's area.

To judge: is the claim true?

What the machine found:
- `crates/publet-core/src/cid.rs:388`: // covers: Cid, Cid::of
- `crates/publet-core/src/cid.rs:407`: // covers: Cid
- `crates/publet-core/src/cid.rs:426`: // covers: Cid::of, Cid::verifies
- `crates/publet-core/src/cid.rs:434`: // covers: HashAlg::digest, Cid::of
- `crates/publet-core/src/cid.rs:459`: // covers: Cid
- 48 `// covers:` comments in all; spot-check that each test exercises what it claims
<!-- /rule -->

<!-- rule 4.1 review -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/`

Verdict: Met. Finding 6 fell short when judged for 0.4.0 and is fixed (see Sections met). Judged again for 0.3.1 after `a0f096e`: `fuzz/` did not change, and `sign` still takes a seed held on this machine. The machine's `verify` line is wrong: `fuzz/fuzz_targets/signature_verify.rs` calls `verify` directly, with both algorithms, and calls `attach`. Both `verify` and `verifying_key` predate 0.3.0. `verifying_key`, `sign` and `sign_legacy_ed25519` take a seed held on this machine, not outside input. `decode` and `decode_with_limit` are reached by `cbor_decode`. `Object::parse` and `Unverified::verify` are reached by `object_parse`, and `Cid`'s parser by `cid_parse`.

The standard, section 4. Untrusted input: Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a **cargo-fuzz target** in `fuzz/`.

To judge: is any entry point missing a target?

What the machine found:
- fuzz targets: cbor_decode, cid_parse, defines_parse, log_verify, object_parse, signature_verify
- `crates/publet-core/src/cbor/decode.rs:56`: `decode` is reached by a fuzz target
- `crates/publet-core/src/cbor/decode.rs:84`: `decode_with_limit` is reached by a fuzz target
- `crates/publet-core/src/object.rs:166`: `parse` is reached by a fuzz target
- `crates/publet-core/src/sig.rs:253`: `verify` reads outside input, no fuzz target reaches it as far as calls can be followed, and it is new since publet-core-v0.3.0: does it need one?
- `crates/publet-core/src/sig.rs:417`: `verifying_key` reads outside input, no fuzz target reaches it as far as calls can be followed, and it is new since publet-core-v0.3.0: does it need one?
<!-- /rule -->

<!-- rule 5.5 review -->
### §5.5 The README is short and different from the crate docs

Verdict: Met. Judged again for 0.3.1 after `a0f096e`. The Usage line gives `publet-core = "0.3"`, which resolves to 0.3.1. That is right for this release, so finding 2, which blocked the 0.4.0 judgment, no longer applies. The README example builds an object and signs nothing, so `sign`'s change leaves it true. It has a Documentation link that says what the docs cover, one example, the minimum Rust version (1.88, as in `rust-version`), and Security.

The standard, section 5. Packaging and metadata: The **README** is short and different from the crate docs: - a Documentation link that says what the docs cover; - Usage; - one example; - Minimum Rust version; - Security: how to report, and where the checks are described.

What the machine found:
- `crates/publet-core/README.md`: sections publet-core | Documentation | Usage | Example | Minimum Rust version | Security
<!-- /rule -->

<!-- rule 7.1 review -->
### §7.1 `SECURITY.md`

Verdict: Met. Finding 7 fell short when judged for 0.4.0 and is fixed: SECURITY.md says five bugs and lists the `cid_parse` find (`SECURITY.md:76-84`, which `crates/publet-core/SECURITY.md` matches). It gives private reporting through the Security tab, and what is checked and when, which matches `.github/workflows/ci.yml`. The fuzzing paragraph, changed since 0.3.0, is true. Its targets include `defines_parse`, and `signature_verify` checks both algorithms. SECURITY.md says nothing about `sign`, so `a0f096e` leaves it true. There is no target for `publet_net::wire::unpack` or `publet_graph::Attested::read`.

Judged again after `1f8a505` (nightly #180 and the pubrules 0.66.2/0.67.0 moves): unchanged. Since `3a6df5e` publet's own workflow files changed only in pins: `ci.yml` calls pubrules' `rust-ci.yml` at v0.67.0 (was v0.65.1) and passes the plan's new `release` block (`records`/`versions` globs); the release workflow moved to pubrel v0.10.2 and the integrations scan to v0.27.11. The workflows `rust-ci.yml` calls moved with it: `job-tested.yml` (pubrules#399, `fa890fb`) now treats a release pull request's commit, one that changes only release records, non-code files and manifest version lines, as already tested, so the jobs publet's plan marks `untested` (gates with cargo deny and cargo vet, OSV-Scanner, and fuzz on push) take the merge base's run for that commit instead of running again. The verdict stands: such a commit has the same code and the same dependency set as its merge base, whose run did check them; every other pull request and push to `main` runs these checks as before, the merge queue still runs fuzz, and the nightly schedule runs all of them. `pubrules audit prepare` at `1f8a505` still matches each check `SECURITY.md` names to `ci.yml` on the same events.

Judged again after `8311ee0`: unchanged. That commit adds supported-versions rows for publet-graph and publet-lint (the latest 0.6.x), links their `SUPPLY-CHAIN.md` files, and names `publet_graph::attest::Attested::read` by its real path; nothing this package's verdict rests on changed.

The standard, section 7. Supply chain and security: **`SECURITY.md`** says how to report a vulnerability (private reporting), what is checked and when, and what fuzzing has found. Every repository has one.

What the machine found:
- `crates/publet-core/SECURITY.md:31`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:36`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:40`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:43`: cargo deny, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:43`: cargo vet, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:43`: OSV-Scanner, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:65`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:66`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:69`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:70`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
- `crates/publet-core/SECURITY.md:73`: fuzzing, run by .github/workflows/ci.yml (pull_request, push, schedule, workflow_dispatch)
<!-- /rule -->

<!-- rule 10.1 review -->
### §10.1 Writing

Verdict: Worth considering, finding 10. Otherwise met. The new prose is plain, and it names its sources: Section 10.5 of the specification is "Rotation, Revocation, Timestamping", FIPS 204, RFC 8032 and pubsign's verify-only rule. Judged again for 0.3.1 after `a0f096e`. `sign`'s docs say that it still makes Ed25519 signatures exactly as 0.3.0 did, which a run against 0.3.0 confirms. They say that `sign_legacy_ed25519` refuses an empty purpose, which its example checks. "Deterministic" appears only on `sign_legacy_ed25519`, where it is true and its example checks it. `sign`'s refusal of Ed25519 is described as coming in 0.4.0, not as done, but one sentence puts it in the present tense (finding 10). No doc says that `sign` refuses Ed25519 now.

Judged again after `8311ee0`: unchanged. The new `SECURITY.md` lines are two table rows, two links and a corrected module path: plain, with no semicolons joining ideas.

The standard, section 10. Writing: Plain, specific sentences. Say what something does and why. No marketing, no "simply" or "just", no claims nobody checked. - One idea per sentence. If a sentence needs a semicolon to carry two, split it. - Name things exactly: the type, the function, the RFC section. - Never describe something that is planned as done.

What the machine found:
- `crates/publet-core/src/cid.rs:150`: two ideas joined by a semicolon
- `crates/publet-core/src/lib.rs:126`: two ideas joined by a semicolon
- `crates/publet-core/src/sig.rs:222`: two ideas joined by a semicolon
<!-- /rule -->

## Carried from 0.3.0

Nothing carried: audit/publet-core-0.3.0.md at publet-core-v0.3.0: it has no scopes block (written before pubrules recorded scopes). Its findings were carried forward by hand above, where they still hold.

## Sections met

- **Fixed before release (was finding 18, falling short, §2.3).** `sign_legacy_ed25519`'s `# Errors` now opens "The first of these checks to fail, in this order:" and lists `PurposeContainsNul`, `MalformedSecretKey`, `Request`, as the code checks them. `sign`'s doc also now says it "will refuse" Ed25519 from 0.4.0, and joins no two ideas with a semicolon (finding 10's new instance). What the finding said:
  **`sign_legacy_ed25519`'s `# Errors` does not say which error comes first** (section 2.3; `src/sig.rs:368-374`). New for 0.3.1, judged after `a0f096e`. It lists `MalformedSecretKey`, then `PurposeContainsNul`, then `Request` for an empty purpose. The code checks them in another order: `PurposeContainsNul` first (through `signing_message`), then `MalformedSecretKey`, then the empty purpose. In a run, a 5-byte seed with a NUL in the purpose gave `PurposeContainsNul`, and a 5-byte seed with an empty purpose gave `MalformedSecretKey`. `sign`'s section, just above, says "the first of these checks to fail, in this order", so the two signers' docs now differ. The 0.4.0 judgment called this list exact and in the code's order. The order part was wrong. Fix, docs only, at `src/sig.rs:368-374`:
    ```
    /// # Errors
    ///
    /// The first of these checks to fail, in this order:
    ///
    /// - [`SigError::PurposeContainsNul`] if `purpose` contains `0x00`.
    /// - [`SigError::MalformedSecretKey`] if `secret_key` is not a 32-byte
    ///   seed.
    /// - [`SigError::Request`] if `purpose` is empty, as [`sign`] refuses it
    ///   for ML-DSA-87 (and, for Ed25519, does not yet).
    ```
- **Fixed before release (were findings 3-7, falling short).** In the commit after these were judged:
  - `sign`'s `# Errors` gives Ed25519's one error, whatever the arguments, and ML-DSA-87's three in the order the code checks them. Judged again for 0.3.1 after `a0f096e`: `sign` signs Ed25519 again, and its `# Errors` now gives Ed25519's two errors in the order the code checks them (§2.3);
  - `verify`'s `BadSignature` bullet says Ed25519 is checked with ed25519-dalek's `verify_strict`, as pubsign's is;
  - `verifying_key` names both algorithms' seeds and pubsign's refusal; `attach` lists its errors in order, `PurposeContainsNul` among them;
  - `fuzz/fuzz_targets/signature_verify.rs` checks with both algorithms and calls `attach` on an arbitrary request, its target matching the request half the time; 2,894,398 runs in two minutes found nothing;
  - SECURITY.md lists the `cid_parse` `spare-character` find, and says five bugs.
  What the findings said:
  3. **`sign`'s `# Errors` does not say which error wins** (section 2.3; `src/sig.rs:298-303`). It lists `Request` "for `SigAlg::Ed25519`", then `MalformedSecretKey` "if `secret_key` is not a 32-byte seed", then `PurposeContainsNul` "if `purpose` contains `0x00`". For Ed25519, the last two never happen. In a run, `sign(SigAlg::Ed25519, …)` gave `Request` ("ed25519 is legacy: it verifies old signatures and signs nothing new") for a 31-byte seed, for a purpose holding a NUL, and for an empty purpose. For ML-DSA-87, the errors come in this order: `PurposeContainsNul` first, then `MalformedSecretKey`, then `Request`. A 31-byte seed with an empty purpose gives `MalformedSecretKey`. The list also wraps oddly at `src/sig.rs:298-300` ("for an" on a line of its own). Suggested text:
     - "For `SigAlg::Ed25519`, always [`SigError::Request`] (pubsign's verify-only rule), whatever the other arguments."
     - "For ML-DSA-87, in this order: [`SigError::PurposeContainsNul`] if `purpose` contains `0x00`; [`SigError::MalformedSecretKey`] if `secret_key` is not a 32-byte seed; [`SigError::Request`] if `purpose` is empty or pubsign refuses the seed."

     `sign_legacy_ed25519`'s list (`src/sig.rs:354-358`) is in the order the code checks, and it is exact. (Corrected for 0.3.1: it is not in the code's order, and does not say which error comes first. That is finding 18.)
  4. **`verify`'s docs do not say that Ed25519 is checked strictly** (section 2.3; `src/sig.rs:226-227`). This answers the 0.3.0 audit's finding 10 in code. `verify` now calls `verify_strict` (`src/sig.rs:279`), as pubsign 0.1.1 does (`src/registry.rs:140`). Only a code comment (`src/sig.rs:276-278`) says so. The `# Errors` promise "Fails only if" and gives `BadSignature` "if the signature does not verify". It does not say by which rule. A run showed the rule matters. With the identity point as the public key and the signature R = identity, S = 0, ed25519-dalek's `verify` accepts any message, and `verify_strict` and this crate's `verify` refuse it (`BadSignature`). A caller who compares this crate with another RFC 8032 verifier needs to know which rule applies. Suggested addition to the `BadSignature` bullet: "For Ed25519, the check is ed25519-dalek's `verify_strict`, as pubsign's is: a signature with a small-order public key is refused, even where RFC 8032's check would pass."
  5. **The `# Errors` of `verifying_key` and `attach` are not exact.** Carried forward from 0.3.0, finding 3, unchanged.
     - `verifying_key` (`src/sig.rs:400-403`) names only "a 32-byte Ed25519 seed". It does not mention ML-DSA-87's seeds, nor `SigError::Request` when pubsign refuses one.
     - `attach` (`src/sig.rs:541-547`) promises "Fails only if", but its list leaves out `SigError::PurposeContainsNul`. Its code returns that error, through `signing_message`, for a request whose purpose holds a NUL (`src/sig.rs:560`).
  6. **Signature checking is not fully fuzzed** (section 4.1; `fuzz/fuzz_targets/signature_verify.rs`). Carried forward from 0.3.0, finding 4. The target still calls `verify` with `SigAlg::Ed25519` only. Through `verify`, it now reaches the strict path. The ML-DSA-87 branch of `verify` and `attach` have no target in this crate. SECURITY.md now says that ML-DSA-87 checking is fuzzed in pubsign. That is accurate, but pubsign's fuzzing does not reach this crate's purpose check, `signing_message`, the `From<pubsign::Error>` mapping or `attach`'s `message_id` check.
  7. **SECURITY.md does not list the 0.3.0 release's fuzzing find** (section 7.1; `SECURITY.md:73-84`, which `crates/publet-core/SECURITY.md` matches). Carried forward from 0.3.0, finding 5. It still says fuzzing found "four bugs", and it lists them. It does not list the `cid_parse` find that `fuzz/regressions/cid_parse/spare-character` keeps: a spare base32 character after a SHA-384 digest.
- **Fixed before release, or no longer applying (were findings 1 and 2, blocking, §3.4 and §5.5).** Judged again for 0.3.1 after `a0f096e`. Finding 1's fix holds: the three tests still call only `sign_legacy_ed25519`, and their comments name it. The two tests that call `sign` with Ed25519 at 0.3.1 claim both functions (§3.4). Finding 2 does not apply to 0.3.1. `a0f096e` set the README back to `publet-core = "0.3"`, which resolves to 0.3.1 and is right for this release. At 0.4.0, `src/sig.rs`'s `a_signature_this_module_produces_verifies_against_itself` now says `// covers: sign_legacy_ed25519, verify`, `sign_rejects_a_malformed_secret_key` says `// covers: sign_legacy_ed25519`, and `tests/vectors.rs`'s `signatures_match_an_independent_implementation` says `// covers: sign_legacy_ed25519, verify, verifying_key`; `make doc-coverage` regenerated TESTING.md, whose `sign` row no longer lists them. `crates/publet-core/README.md:19` gave `publet-core = "0.4"` until `a0f096e`. What the findings said:
  1. **TESTING.md lists three tests against `sign` that never call it** (sections 3.4 and 3.3; `src/sig.rs:703`, `src/sig.rs:749`, `tests/vectors.rs:112`, rendered at `crates/publet-core/TESTING.md:58`). This release moved these tests from `sign(SigAlg::Ed25519, …)` to `sign_legacy_ed25519`, but their comments still claim `sign`:
     - `a_signature_this_module_produces_verifies_against_itself` (`// covers: sign, verify`);
     - `sign_rejects_a_malformed_secret_key` (`// covers: sign`);
     - `signatures_match_an_independent_implementation`, the RFC 8032 vectors (`// covers: sign, verify, verifying_key`).

     TESTING.md renders as `_documentation::testing`, and its `sign` row now names all three. That is a false claim in the docs. Neither the RFC 8032 vectors nor the malformed-key test reaches `sign`. `sign_legacy_ed25519`'s row (`TESTING.md:59`) lacks all three, although they are the tests that exercise it. `make doc-coverage-check` passes, because each name exists. Fix: change the comments to `// covers: sign_legacy_ed25519, verify`, `// covers: sign_legacy_ed25519` and `// covers: sign_legacy_ed25519, verify, verifying_key`, then run `make doc-coverage`. `sign`'s own malformed-seed case is already covered by `mldsa87_signs_and_verifies_for_its_purpose_only` (`src/sig.rs:846-849`).
  2. **The README's Usage line names the previous release** (section 5.5; `crates/publet-core/README.md:19`). It says `publet-core = "0.3"`, which resolves to 0.3.x. That version has no `sign_legacy_ed25519`, and its `sign` still makes Ed25519 signatures. pubrel does not rewrite this line: at 0.3.0 it was edited by hand (`7aebd45`). Fix: `publet-core = "0.4"`. The README example builds an object and signs nothing, so it is still true at 0.4.
- **The 0.3.0 audit's findings 8, 9 and 10 (worth considering).** Judged again for 0.3.1 after `a0f096e`:
  - Finding 8 is answered in the docs, and its change to the code is put off to 0.4.0. `sign` still makes Ed25519 signatures (`src/sig.rs:343-352`). Its docs now say so, point to `sign_legacy_ed25519`, and say that `sign` refuses Ed25519 from 0.4.0. Docs and code agree.
  - Finding 9 is answered for the named signer only. `sign_legacy_ed25519` and `sign` with ML-DSA-87 refuse an empty purpose with the same `SigError::Request`. `sign` with Ed25519 still signs for one, as 0.3.0 did, and its docs say so.
  - Finding 10 is answered: `verify` uses `verify_strict`, as pubsign does, and its docs say so.

  `verify` still accepts an empty purpose for both algorithms, which lets legacy signatures made before this release still verify.
- **Version 0.3.1 (§6, Cargo's convention):** right. Judged again for 0.3.1 after `a0f096e`. The 0.4.0 judgment rested on `sign` refusing Ed25519, which `a0f096e` undid. Against 0.3.0, this release adds `sign_legacy_ed25519` and makes `verify`'s Ed25519 check strict. `sign` gives the same result as 0.3.0 for every Ed25519 input tried (24 cases, see Claims verified), and its ML-DSA-87 path is unchanged. No public item was removed, and no signature or error variant changed. `cargo semver-checks` against `publet-core-v0.3.0` passes at the minor level (202 checks) and the patch level (229 checks), with no update required. cargo-semver-checks cannot see a behaviour change. The one here is `verify_strict`, which refuses only signatures with a small-order key or a non-canonical `R`. An honest signer does not make those, and every Ed25519 signature in this repository's corpus passes. It is recorded as `security`, which fits a fix at `z`. The recorded rows match: `added`, `security` and `internal`, with no `changed` or `removed`. The `added` row says that `sign` "will refuse it from 0.4.0", which is a plan, stated as one. §9.3 is for crates with only a binary target and does not apply.
- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, MSRV:** the section states 1.88 and the policy. `cargo +1.88 check` passes with ed25519-dalek 3.0.0's `verify_strict`.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not. No variant was added.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings (run again for this audit, and again at `a0f096e`).
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Claims verified

These were run for this audit, from a scratch crate outside the repository that depends on publet-core by path and on ed25519-dalek 3.0.0:

- The key and signature from `verify_refuses_a_small_order_ed25519_key` are both the identity point, with R = identity and S = 0. With them, ed25519-dalek's `verify` returns `Ok`, `verify_strict` returns an error, and `publet_core::verify` returns `BadSignature`.
- `sign(SigAlg::MlDsa87, …)` returns `MalformedSecretKey` for a 31-byte seed, also when the purpose is empty, and `PurposeContainsNul` for a NUL in the purpose.
- `sign_legacy_ed25519` returns `MalformedSecretKey` for a 31-byte seed with an empty purpose, and `PurposeContainsNul` for a NUL with a 31-byte seed.

Run again for 0.3.1 at `a0f096e`, from a scratch crate that depends on publet-core 0.3.0 from crates.io and on this checkout's publet-core by path:

- `sign(SigAlg::Ed25519, …)` gives the same result in both, signature or error, for 24 cases: three seeds (32 bytes of 7, 32 bytes of 0, 5 bytes), four purposes (`authored`, empty, one holding a NUL, `rotation`) and two targets. At 0.4.0 it returned `Request` for each of these, and that run's result no longer holds.
- At `a0f096e`, `sign(SigAlg::Ed25519, …)` returns a 64-byte signature for an empty purpose, and `PurposeContainsNul` for a 5-byte seed with a NUL in the purpose.
- At `a0f096e`, `sign_legacy_ed25519` returns `PurposeContainsNul` for a 5-byte seed with a NUL in the purpose, and `MalformedSecretKey` for a 5-byte seed with an empty purpose (finding 18).
- Of the 646 objects in this repository's `corpus/objects`, 296 are Ed25519 `sig` objects. All 296 verify through `publet_core::verify` (strict) and through ed25519-dalek's `verify`. This is a subset of the 3,485 signatures in the `security` row (finding 9).

These were checked by reading:

- pubsign 0.1.1's `Algorithm::verify` uses `verify_strict` (`src/registry.rs:140`). Its `Algorithm::require_signing`, which returns `Error::VerifyOnly` for Ed25519 (`src/registry.rs:96-99`), is no longer called by `sign` at `a0f096e`.
- `sign_legacy_ed25519` is called by `bin/pub-sign/src/main.rs:181`, `porcelain/src/sign.rs:670` and `tests/vectors.rs:120`, as its docs say.
- Section 10.5 of `design/spec/specification.md` is "Rotation, Revocation, Timestamping". It says that moving a legacy `ed25519` key to `mldsa87` is a rotation that both keys sign.

These were checked with `cargo info`: ciborium 0.2.2, minicbor 2.3.1, dcbor 0.25.2, serde_cbor 0.11.2, cid 0.11.4, pubsign 0.1.1 and ed25519-dalek 3.0.0 are the current versions.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 60 items, 48 functions, 65 hidden setup line(s) |
| `cargo doc -p publet-core --no-deps` | pass (and at `a0f096e`, with `-D warnings`) |
| `cargo clippy -p publet-core --all-targets` | pass (and at `a0f096e`, with `-D warnings`) |
| `cargo test --doc -p publet-core` | pass (61 doctests; again at `a0f096e`) |
| `cargo test -p publet-core`, run again for this audit | pass (unit, properties, vectors and 61 doctests; again at `a0f096e`) |
| scratch crate running `sign`, `sign_legacy_ed25519`, `verify` and ed25519-dalek directly (see Claims verified) | as recorded there |
| scratch crate comparing `sign(SigAlg::Ed25519, …)` at `a0f096e` with publet-core 0.3.0 from crates.io | identical on 24 cases |
| `cargo semver-checks -p publet-core --baseline-rev publet-core-v0.3.0`, at `a0f096e` | pass: `--release-type minor` 202 checks, `--release-type patch` 229 checks, no update required |
| crates.io: the newest release of each Related crates row | 5 asked: 0 newer than prepare saw |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings (prepare's run, and again for this audit) |
| `cargo publish --dry-run --locked -p publet-core` | pass (again at `a0f096e`, in `target/publish-check`) |
| `cargo +1.88 check --locked -p publet-core` (MSRV) | pass (again at `a0f096e`) |
| `make doc-coverage-check` (whole repository) | pass (prepare's run, again for this audit, and again at `a0f096e`) |
| `make vectors-check` (whole repository) | pass (at `e48cde4`; `testdata/` and `tests/vectors.rs` did not change in `a0f096e`) |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request. Other audits were running in the same checkout, so `make check` and `make functional` were not run here.
- **`make lint` (whole workspace):** `cargo clippy -p publet-core --all-targets` was run instead, for the same reason.
- **The `security` row's 3,485 count, beyond this repository's 296:** the other corpora and the tool that counted them are not in the repository.
- **The Related crates claims:** the 0.1.4 audit ran them, and the rows have not changed since.
- **At `a0f096e`, `make vectors-check`, `make supply-chain-check`, `make deny` and `make vet`:** `a0f096e` changed no dependency, test vector or supply-chain file, so their results at `e48cde4` stand. CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "5326704ab2717cef73dbc57b944c918db9a054a4",
 "files": {
  "each:docs": {
   "SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5",
   "crates/publet-core/README.md": "49917d92e8407482750c495b32feb663b6de24a6d155d61a897b9655a13cad80",
   "crates/publet-core/SECURITY.md": "286d92290c55dbe23838ed0d0c43a50c35217e2e2ef953e60cc78195c69efed5"
  },
  "each:features": {
   "tests/features/advisories.feature": "442c256146866134cdbc448d06fb0b6de15bc09745d34ea5c967e3e563fd43fa",
   "tests/features/command_line.feature": "125899d6afb779d1e4bc2f1d1051fdb68d78303dd67a079fe056b066a2ec82f2",
   "tests/features/harness.feature": "f5ec994aca80b57d877c54a14daa74e8c8a724c4fa09fc1ff69a2dba6fc70030"
  },
  "each:sources": {
   "crates/publet-core/src/cbor/decode.rs": "0937f1f12ebd8f6200b1ca0c843d659dc9a82e8af8d263dfe3377aa364058860",
   "crates/publet-core/src/cbor/encode.rs": "9aa35d5a4ef96ffec45a77c7108bb66e50a99711a55e6390b6a4f4a4bb6a51b8",
   "crates/publet-core/src/cbor/mod.rs": "1dd129019784ef378c9a98ff8852cdcef9f86bf694374907bb5746fb8738f5db",
   "crates/publet-core/src/cid.rs": "ae88150f4620a9be7960d6e5b615c1f9b6d3955d08c6f4040a5c2d1ebbf56e96",
   "crates/publet-core/src/error.rs": "5370ea5b5a373e4bce701f6ae99b99f90cb29e309bfdda04cd8dbdcdfda4777b",
   "crates/publet-core/src/lib.rs": "abbacd73f24f0481ad4587167f8958e5c8684b36b5ae37a827dffac5fdbe10c5",
   "crates/publet-core/src/object.rs": "7f7f0b11f7334076da08743bef0cb3148d5948eb31dde6a0295ceb19313c00c0",
   "crates/publet-core/src/sig.rs": "a2d2815a88506df33d4f1dc891af04f796c700e7c8eef32d2eeb23d4da64f53a"
  }
 },
 "package": "publet-core",
 "rules": {
  "1.1": {
   "parts": {
    "crate-docs": "c3c2aa73ab97b6ce55370a16312f85cdfecf8328c7f56a0857a98b752c7bb210"
   },
   "status": "judged",
   "text": "30cc041162470a359b198d701dd3aa28420347da206fd415c8967e1088966d3f"
  },
  "1.2": {
   "parts": {
    "crate-docs": "c3c2aa73ab97b6ce55370a16312f85cdfecf8328c7f56a0857a98b752c7bb210"
   },
   "status": "judged",
   "text": "cddcb43582fd8411f5c0e662a089f2d8bea32f8e941b898e533d61b4f0ab86e1"
  },
  "1.3": {
   "parts": {
    "crate-docs": "c3c2aa73ab97b6ce55370a16312f85cdfecf8328c7f56a0857a98b752c7bb210"
   },
   "status": "judged",
   "text": "f6019b988d7e79ae7a4516440550adbde3ecf5aad35112dec0f292677954c9a6"
  },
  "1.4": {
   "parts": {
    "crate-docs": "c3c2aa73ab97b6ce55370a16312f85cdfecf8328c7f56a0857a98b752c7bb210"
   },
   "status": "judged",
   "text": "edaba4667e35e2984ee6b555eaf4043a0322d43f5000ee3e8cd1e2fba8a047be"
  },
  "1.5": {
   "parts": {
    "crate-docs": "c3c2aa73ab97b6ce55370a16312f85cdfecf8328c7f56a0857a98b752c7bb210"
   },
   "status": "judged",
   "text": "cc05f17216f008bc1e3867682f9471758f9eb53b00112403142d1ad8bb7103fd"
  },
  "1.6": {
   "parts": {
    "crate-docs:related": "ee165fe30fb9dcf691d935248c6f3be460533055a4c5dad79b16a8eb57cbe916",
    "lock:related": "98d789e936ad635fc09a54ba4edc0f04fdd0cf0c448417b56b18637d06d65699"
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
    "testdata": "8b8e7a77cce1134b212b431897f360306f9bf27f8882102695f0cbefdee5c597",
    "tests": "b381679b70f34b1f47b52c60e4f44f65ff43eba0bc54e310aa3f00e6161b5f12"
   },
   "status": "judged",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "parts": {
    "manifest:dev-dependencies": "e603ef082ffef3e718fe7f0a48edd557aba194dc6481fb9200ee519261a286a8"
   },
   "status": "judged",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "parts": {
    "manifest:dev-dependencies": "e603ef082ffef3e718fe7f0a48edd557aba194dc6481fb9200ee519261a286a8",
    "tests": "b381679b70f34b1f47b52c60e4f44f65ff43eba0bc54e310aa3f00e6161b5f12"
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
    "fuzz": "5613ef7dfb7a72b8105b4b050a888d3aee2d1362a0716c63a6fa97f2a075ca81"
   },
   "status": "judged",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "parts": {
    "crate-docs": "c3c2aa73ab97b6ce55370a16312f85cdfecf8328c7f56a0857a98b752c7bb210",
    "readme": "49917d92e8407482750c495b32feb663b6de24a6d155d61a897b9655a13cad80"
   },
   "status": "judged",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "parts": {
    "manifest:dependencies": "34f2fc1b4a9f659be5ed073f6d5289f2103f498b45171f0e4a785b1d80b97cf9",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "c1879c066f2f543d2089591506dec8925cd5af12cc7c565c4918b27028567e0f",
    "workflows": "ac6c410e0e5d7fb9c4a8ee22e25941eee58d3866f9fd4fde6fbe1964ac274acd"
   },
   "status": "judged",
   "text": "6885dd578efd5d54e93f651f32d57ddd1822f7d77dff4f67e7fedd817e19ad95"
  }
 },
 "version": 1
}
```
