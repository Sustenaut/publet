---
package: publet-algorithms
version: 0.3.0
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2026-12-16
auditor: rust-crate-quality
commit: 7aebd45be664ed5b2a8c00d65cefb74bb42135b5
last-release: publet-algorithms-v0.2.2
---

# Quality audit: publet-algorithms 0.3.0

Prepared by `pubrules audit prepare` (pubrules 0.59.0) at `40b093b`, against the Rust crate standard named above. The 18 rules that need judgement were then judged by the rust-crate-quality agent, by reading `src/`, `tests/`, `fuzz/`, `testdata/`, the README, `SECURITY.md` and `Cargo.toml` at `40b093b`. publet-algorithms is a library. 0.3.0 is the version to release (`pubrel next --package publet-algorithms`), after `publet-algorithms-v0.2.2`. This file should be committed with the release's changes.

What changed since 0.2.2 (`git diff publet-algorithms-v0.2.2..HEAD -- crates/publet-algorithms`) is small. The post-quantum work of publet#144 (`3d015cd`) touched this crate only to raise `rust-version` from 1.85 to 1.88, recorded as `changed` in the package publet. The repository moved to `Sustenaut/publet`, which changed links in `src/lib.rs`, the README and `TESTING.md`. No other line of `src/`, `tests/` or `testdata/` changed. So every rule whose code did not change keeps the 0.2.2 audit's verdict, and its findings are carried forward.

One finding blocks the release. The crate root and the README still say the minimum Rust version is 1.85, which is now false. The fix is two lines of documentation.

The machine's findings on the Related crates table were dropped. It reported seven rows with no version and the `semver` row as giving 0.15. Every row in `src/lib.rs:125-132` gives the version after the link, and the `semver` row says 1.0.28: 0.15 is its example of a tool version that is not semver. The two findings on examples that unwrap (`closure`, `topological_order`) were merged into one, finding 5.

## Blocks a release

None. What blocked at `40b093b` was fixed at `7aebd45`: see the first entry under Sections met.

## Falls short of the standard

2. **§2.4 `# Panics`** (`crates/publet-algorithms/src/fixed.rs:253`, `Fixed6::halve_fractional`). Carried forward from 0.2.2, finding 1. The code is unchanged. `value * frac` is a plain `i128` multiplication, where `mul_div`, `times` and `ratio` saturate. For a large value and a large remainder it overflows. It panics where overflow is checked (debug builds, and publet's release builds with `overflow-checks = true`) and wraps elsewhere. `propagate` reaches it through `decay_half_life_days`. The docs say nothing about it. A saturating or checked multiplication would remove the panic. That is a code decision for a person.
3. **§2 error types** (`crates/publet-algorithms/src/graph.rs:100`, `CycleThroughStart`). Carried forward from 0.2.2, finding 2. A public unit struct, neither `#[non_exhaustive]` nor an opaque struct with a `kind()`. The machine's check reads only enums, so it did not see it. Making it `#[non_exhaustive]` stops callers from constructing it, which `closure`'s own example does (`Err(CycleThroughStart)`). That is a breaking change, and 0.3.0 is a release that may carry one. It is a code decision for a person.
4. **§4.1 fuzz targets.** Carried forward from 0.2.2, finding 3. `fuzz/fuzz_targets/log_verify.rs` covers `log::verify_inclusion` and `log::verify_consistency`, which the machine asked about. Two other entry points that read input from outside still have no target. The new `defines_parse` target fuzzes `publet-graph`, not this crate.
   - `h3::Cell`'s `FromStr` and `Cell::from_bits` (`src/h3.rs:231`, `src/h3.rs:100`). They parse text from objects and from `pub get` path segments.
   - `membership::verify` (`src/membership.rs:227`). It checks proofs that come from someone else. It calls `verify_inclusion`, which is fuzzed. Its own absence logic is not.
5. **§2 examples use `?`** (`crates/publet-algorithms/src/graph.rs:127`, `crates/publet-algorithms/src/graph.rs:226`, `crates/publet-algorithms/src/lib.rs:85`). `closure`'s example, `topological_order`'s, and the crate root's dependency-order example take the `Ok` value with `.unwrap()`. The standard asks for `?`, with `# Ok::<(), Box<dyn std::error::Error>>(())` hidden. The code is unchanged since 0.2.2, whose audit did not report it. Neither error type implements `std::error::Error`: `closure` fails with `CycleThroughStart`, and `topological_order` with a `Vec<String>` path. So `?` into `Box<dyn std::error::Error>` does not compile, and the documentation cannot meet the rule alone. Implementing `Error` (and `Display`) for `CycleThroughStart` would let `closure`'s example use `?`. `topological_order`'s needs an error type of its own, a breaking change. Both are code decisions for a person.
6. **§10 writing** (`crates/publet-algorithms/src/h3.rs:46`). The doc comment on the private constant `CELL_MODE` reads "The mode a cell identifier carries; other modes name edges and vertices." Two ideas are joined by a semicolon, which §10 asks to split. It is on a private item, so docs.rs does not render it. Every rendered page was read, and none has a sentence of that kind.

## Worth considering

7. **§5.5 README Usage** (`crates/publet-algorithms/README.md:22`). The Usage block says `publet-algorithms = "0.2"`. Below 1.0, Cargo reads that as `>=0.2.0, <0.3.0`, so a reader of the 0.3.0 README who copies it gets 0.2.2. It should say `"0.3"`, fixed together with finding 1.
8. **§2 examples use `?`** (`crates/publet-algorithms/src/h3.rs:171`). `Cell::parent`'s example unwraps an `Option`. `?` would need `.ok_or(...)`, and the example also shows the `None` case, so `.unwrap()` may be the clearer choice here.
9. **§3.1 independence of test vectors.** Carried forward from 0.2.2, finding 9. `testdata/fixed.json` and `testdata/versions.json` are generated by this project's own `tools/vectors/generate.py`. That is less independent than `log.json` (the Certificate Transparency project's roots) and `h3.json` (h3-py 4.5.0). For `version::satisfies`, the `semver` crate's `VersionReq` could serve as an oracle for the caret form on three-part versions, as a dev-dependency.
10. **§7.1 `SECURITY.md:65`.** Carried forward from 0.2.2, finding 10. It says the code is "fuzzed on every change". CI skips fuzzing on a pull request that touches no Rust code, Cargo files, `fuzz/` or workflow files (RS-FUZZ-02), so "on every change to the code" would be exact. The file is byte-identical to the repository's `SECURITY.md`, so it should change everywhere at once.
11. **§2 stack depth.** Carried forward from 0.2.2, finding 11. `graph::topological_order` (its inner `visit`) and `tree::Node::hash` recurse. A long enough dependency chain or a deep enough tree exhausts the stack and aborts the process. Their `# Complexity` sections say so. Whether to bound the depth or iterate instead is a code decision.
12. **`src/propagate.rs:285`, `reachable_within`.** Carried forward from 0.2.2, finding 12. It runs all `distance` rounds even after the frontier is empty, so `u32::MAX` loops about 4×10⁹ times for nothing. Its `# Complexity` says so. Stopping on an empty frontier would change no result.
13. **§5 `Cargo.toml` `description`.** Carried forward from 0.2.2, finding 13. It lists every module except `graph` and `version`. The README and crate root list all eight.

## Sections met

- **Fixed before release, at `7aebd45` (was finding 1, blocking):** the crate root (`src/lib.rs:140`) and the README now give Rust 1.88, the `rust-version`, and say it is publet-core's; "the first release with the 2024 edition" is gone, from the `Cargo.toml` comment too. The README's usage now names `"0.3"` (finding 7).
- **§1.1, what the crate is for:** one sentence (`src/lib.rs:2-5`), then a runnable example of its central use: an inclusion proof checked against the log's root, and a forged entry refused.
- **§1.2, Overview:** a table of the eight modules, each linked, and the invariant they keep: a fixed order, so the same input gives the same output down to the bit (`src/lib.rs:28-43`).
- **§1.3, map:** `src/lib.rs:45-57` links every later section of the page (Examples, Why this crate?, Related crates, Crate features, Minimum Rust version, Versioning) and the four documents in `_documentation`.
- **§1.4, Examples:** three `## Example:` blocks, and they show failures and edge cases: a value proved absent, a dependency cycle reported as its path, and a ratio truncated rather than rounded.
- **§1.5, Why this crate?:** concrete. It says what belongs in the crate (nothing of publet's, enforced by `tools/check-deps.py`) and why floating point cannot give results that are the same for everyone.
- **§1.6, Related crates:** every row gives the version checked and why this crate takes another approach. Each version exists on crates.io (`cargo info`, run for this audit): ct-merkle 0.3.0, rs_merkle 1.5.0, petgraph 0.8.3, pathfinding 4.16.0, rust_decimal 1.43.0, h3o 0.11.0, h3ron 0.18.0, semver 1.0.28. pathfinding 4.17.0 and h3o 0.11.2 have since been published. The rows give the versions their claims were checked at. The claims were checked again for this audit against each crate's published source in the local cargo registry. pathfinding's `topological_sort` returns `Result<Vec<N>, N>`, a single node. rs_merkle's `concat_and_hash` hashes `left || right` with no `0x01` prefix. petgraph implements `UnitMeasure` only for floating-point types. h3o's `LatLng` holds `f64`. h3ron depends on `h3ron-h3-sys`. The ct-merkle claim is checked by `tests/oracles.rs`, which passes.
- **§2.3, `# Errors`:** each fallible function's section is worded as a promise ("Fails only ..."): `graph::closure`, `graph::topological_order` and `h3::Cell::from_bits` (`src/graph.rs:105`, `src/graph.rs:203`, `src/h3.rs:87`). Unchanged since 0.2.2.
- **§2.4, `# Panics`:** `Fixed6::mul_div`, `Fixed6::ratio`, `propagate` and `propagate_within` give the exact condition. See finding 2 for `halve_fractional`.
- **§2.5, domain sections:** every traversal and proof has a `# Complexity` section, 17 in all, in `log`, `membership`, `graph`, `propagate` and `tree`. Where it matters, they say how cost is bounded on input from a peer. No result depends on the platform.
- **§2.7, word size:** sizes and indexes that come with a peer's proof are `u64` (`verify_inclusion`, `verify_consistency`, `membership::Proof`). The `usize` the machine found indexes this machine's memory: `inclusion_proof`'s `index` and `consistency_proof`'s `m` index a slice of leaves held in memory, and `Membership::len` counts members held in memory.
- **§3.1, independent vectors:** `log.json` checks roots published by the Certificate Transparency project, and `h3.json` comes from h3-py 4.5.0, the H3 project's binding of its C library. Each case names its source. See finding 9 for `fixed.json` and `versions.json`.
- **§3.2, property tests:** proptest runs over random logs in `tests/oracles.rs` and random graphs in `tests/graph.rs`. `tests/log.rs` checks every `(m, n)` round-trip up to `n` of 48.
- **§3.3, oracle:** `ct-merkle` is a dev-dependency only, and `tests/oracles.rs` compares roots, audit paths and consistency proofs with it byte for byte.
- **§3.4, `// covers:` claims:** spot-checked and true. `src/fixed.rs:295-338` exercise `from_integer`, `from_scaled`, `mul_div`, `ratio` and `halve_fractional` as claimed. `tests/membership.rs:112-140` exercise `new`, `root`, `len`, `prove`, `verify` and `diff` as claimed. `tests/oracles.rs:40-58` compare `root`, `leaf_hash`, `inclusion_proof` and `consistency_proof` with ct-merkle. `src/h3.rs:266` and `src/h3.rs:275` exercise `from_bits`, `resolution`, `parent` and `contains`.
- **§5.5, README:** 51 lines. It has a Documentation link that says what the docs cover, Usage, one example, Minimum Rust version and Security. It is short and differs from the crate docs. See finding 1 for its MSRV line and finding 7 for its Usage version.
- **§7.1, SECURITY.md:** private reporting through the Security tab, what is checked on every pull request, every push to `main`, nightly and in every release, matching `.github/workflows/ci.yml`. It names the four bugs fuzzing found. The supported-version table names the `publet-algorithms-vX.Y.Z` tags, which exist (`v0.1.0` to `v0.2.2`). See finding 10.
- **§1, features:** the Crate features section names every feature Cargo.toml declares.
- **§1, versioning:** Cargo's convention, and the API checked by cargo-semver-checks, as release.json sets.
- **§2, error types:** every public error enum is `#[non_exhaustive]` or says why not. See finding 3 for the struct `CycleThroughStart`.
- **§2, hidden setup:** no example hides a setup line.
- **§5, metadata:** description, licence, repository, documentation, keywords, categories, `include` and `rust-version` are set, with docs.rs metadata.
- **§5, include:** every pattern is anchored with `/`.
- **§5, publish-check:** pubrules.mk's `publish-check` builds in `target/publish-check`.
- **§5, docs.rs:** the packaged crate's docs build on nightly with docs.rs's flags, with no warnings.
- **Not applicable to a library:** §9.1, §9.2, §9.3, §9.4, §9.5, §9.6, §9.7, §9.8.

## Checks run

| Check | Result |
|---|---|
| public items read (pubrules) | 63 items, 51 functions, 0 hidden setup line(s) |
| `cargo doc -p publet-algorithms --no-deps` | pass |
| `cargo clippy -p publet-algorithms --all-targets` | pass |
| `cargo test --doc -p publet-algorithms` | pass (58 doctests) |
| docs.rs build: packaged crate, `cargo +nightly doc --no-deps --all-features` with `--cfg docsrs -Z unstable-options --generate-link-to-definition -D warnings` | pass, no warnings |
| `cargo publish --dry-run --locked -p publet-algorithms` | pass |
| `cargo +1.88 check --locked -p publet-algorithms` (MSRV) | pass |
| `make doc-coverage-check` (whole repository) | pass |
| `make vectors-check` (whole repository) | pass |
| `make supply-chain-check` (whole repository) | pass |
| `make deny` (whole repository) | pass |
| `make vet` (whole repository) | pass |

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.
- **Related crates' behaviour by running them:** their claims were checked from published source and `cargo info`, not by building the crates.
