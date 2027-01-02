---
package: publet-cli
version: 0.11.1
standard: 45390b67d5e4cbf27491f4de7ea4a2ca013482e4ebc474978fd5a1d49c65e163
blocking: 0
date: 2027-01-02
auditor: pubrules audit prepare (pubrules 0.86.0), judged by Claude
commit: 945a614496d95aa109bca4ea85c768cb287ef450
last-release: v0.11.0
---

# Quality audit: publet-cli 0.11.1

Prepared by `pubrules audit prepare` at `945a614` plus uncommitted changes, against the Rust crate standard named above. publet-cli is a command-line tool (binary only): section 9 applies. 0.11.1 is the version to release (`pubrel next --package publet-cli`), after `v0.11.0`.

Every rule a machine can decide is decided below, each finding with its file and line. 0 rule(s) that need judgement are under "Needs review", each with its mark and what the machine found for it; 15 more carry their verdict from 0.11.0, whose report judged them, since nothing they depend on has changed. `pubrules audit --check` refuses this report while any mark remains: a person judges each rule, writes the verdict in the rule's block in place of the mark (keeping its `<!-- rule -->` lines, so the next release can carry it), moves what they find into the sections above with `blocking` counted again. `pubrules audit draft --package publet-cli` drafts those verdicts for that review. This file should be committed with the release's changes.

## Blocks a release

None. The finding of the prepare, RS-PKG-01, is that crates.io has no publet-eval or publet-quantity 0.7.0 yet: see Sections met.

## Falls short of the standard

2. **§9.1 README** (`README.md`). the README has no why this tool section.
3. **§9.1 README** (`README.md`). the README has no related tools section.
4. **§9.1 README** (`README.md`). the README has no installation section.
5. **§9.1 README** (`README.md`). the README has no Minimum Rust version section.
6. **§4.1 fuzz targets**. carried from 0.6.1, unchanged: `ProseClaim::from_object`, the `published.json` list and `Attested::read` read outside input without a fuzz target. The new code reads `key-link` objects from a parent corpus through `Object::parse`, which `object_parse` fuzzes, and adds no parser of its own (carried from 0.11.0).
7. **§9.4 end-to-end tests**. carried from 0.6.1: no scenario runs `pub witness` (carried from 0.11.0).
8. **§10.1 Writing** (`README.md`). carried from 0.6.1: README paragraphs join two ideas with a semicolon (the lines under §10.1 below) (carried from 0.11.0).

## Worth considering

9. **§3.2 property tests** (`porcelain/Cargo.toml`). proptest is not a dev-dependency.
10. **§9.2 module docs**. 333 private items have no docs (`clippy::missing_docs_in_private_items`); the first are under Needs review.
11. **§9.2 module docs**. 333 private items have no docs (`clippy::missing_docs_in_private_items`), the first under Judged rules. The five new ones are the fields of `Earlier` (`porcelain/src/sign.rs:904` to `908`) (carried from 0.11.0).
12. **§9.4 end-to-end tests** (`tests/features/porcelain/attest.feature`). carried from 0.8.0: no scenario runs `pub bundle` after the cutoff (carried from 0.11.0).
13. **§9.5 usage text** (`porcelain/src/main.rs:212`). `pub key --help` names no subcommand and no flag of its own, only the common options, as since 0.6.0. `pub key link`, `--to`, `--kms`, `--public-key` and `--from-retired` are printed only in `KEY_USAGE`, after an unknown subcommand, and only inside a workspace. Listing them in `pub key --help` needs a change to the `key` command's `options`, which is code (carried from 0.11.0).

## Needs review

None.

## Carried from 0.11.0

<!-- rule 3.1 carried -->
### §3.1 Test vectors from independent sources (carried from 0.11.0)

Verdict: Met, as at 0.10.0.

Neither the rule's words nor what it depends on (`testdata`, `tests`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 3.2 carried -->
### §3.2 Property tests (carried from 0.11.0)

Verdict: Worth considering, as at 0.10.0 (finding 9).

Neither the rule's words nor what it depends on (`manifest:dev-dependencies`, `each:sources`, `each:features`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 3.3 carried -->
### §3.3 Oracles (carried from 0.11.0)

Verdict: Met, as at 0.10.0.

Neither the rule's words nor what it depends on (`manifest:dev-dependencies`, `tests`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 3.4 carried -->
### §3.4 Every test says what it covers (carried from 0.11.0)

Verdict: Met, as at 0.10.0 (optional for a program, §9.7).

Neither the rule's words nor what it depends on (`each:sources`, `each:features`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 4.1 carried -->
### §4.1 Every function that parses or verifies something from outside (bytes, text, proofs, signatures) has a cargo-fuzz target in `fuzz/` (carried from 0.11.0)

Verdict: Falls short, as at 0.10.0 (finding 6).

Neither the rule's words nor what it depends on (`fuzz`, `each:sources`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 5.5 carried -->
### §5.5 The README is short and different from the crate docs (carried from 0.11.0, as judged for 0.10.0)

Verdict: Falls short, as at 0.9.0, by the four README sections §9.1 lists (findings 1 to 4).

Neither the rule's words nor what it depends on (`readme`, `crate-docs`) changed since 0.10.0, whose report (`audit/publet-cli-0.10.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 7.1 carried -->
### §7.1 `SECURITY.md` (carried from 0.11.0)

Verdict: Met, as at 0.10.0.

Neither the rule's words nor what it depends on (`security`, `workflows`, `release-json:security`, `manifest:dependencies`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.1 carried -->
### §9.1 Its documentation is its README and its `--help` (carried from 0.11.0)

Verdict: Falls short, by the four README sections (findings 1 to 4) as at 0.10.0, as at 0.10.0.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.2 carried -->
### §9.2 Module docs still matter (carried from 0.11.0)

Verdict: Met for module docs, as at 0.10.0, with undocumented private items worth considering (finding 10).

Neither the rule's words nor what it depends on (`each:sources`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.3 carried -->
### §9.3 Its versioned interface is what users depend on (carried from 0.11.0)

Verdict: Met.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.4 carried -->
### §9.4 Its behaviour is tested end to end (carried from 0.11.0)

Verdict: Falls short, as at 0.10.0 (finding 7): only `pub witness` is run by no scenario.

Neither the rule's words nor what it depends on (`each:sources`, `each:features`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.5 carried -->
### §9.5 Its usage text is documentation (carried from 0.11.0)

Verdict: Met, with finding 12 worth considering.

Neither the rule's words nor what it depends on (`usage`, `readme:commands`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.7 carried -->
### §9.7 `// covers:` comments (carried from 0.11.0)

Verdict: Met, as at 0.10.0: optional for a program, and none are added in `porcelain/`.

Neither the rule's words nor what it depends on (`each:sources`, `each:features`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

<!-- rule 9.8 carried -->
### §9.8 Related tools (carried from 0.11.0, as judged for 0.6.1)

Verdict: Nothing to judge: the README names no related tools (finding 6), as at 0.6.0.

Neither the rule's words nor what it depends on (`readme:related`, `lock:related`) changed since 0.6.1, whose report (`audit/publet-cli-0.6.1.md`) gives the reasons.
<!-- /rule -->

<!-- rule 10.1 carried -->
### §10.1 Writing (carried from 0.11.0)

Verdict: Falls short, as at 0.10.0 (finding 8): README paragraphs join two ideas with a semicolon, on the lines the machine lists.

Neither the rule's words nor what it depends on (`each:sources`, `each:docs`) changed since 0.11.0, whose report (`audit/publet-cli-0.11.0.md`) gives the reasons.
<!-- /rule -->

## Sections met

- **RS-PKG-01, `make publish-check`: met once publet-graph 0.7.0, publet-eval 0.7.0 and publet-quantity 0.7.0 are on crates.io.** The prepare found `cargo publish --dry-run -p publet-cli` failing, as no publet-eval or publet-quantity 0.7.0 is on crates.io. This is why 0.11.1 exists: 0.11.0 required publet-eval and publet-quantity ^0.6.1, and the 0.6.1 on crates.io build on publet-graph 0.6, so the packaged `pub` held two publet-graph versions and failed with E0308 in `compose.rs` and `why.rs`. The 0.11.0 report judged the same check met once the crates published with it were on crates.io, and missed that those two were not among them. Packaged together, as in `cargo publish --dry-run --locked --allow-dirty -p publet-graph -p publet-lint -p publet-store -p publet-domain -p publet-net -p publet-eval -p publet-quantity -p publet-cli`, all eight build, each against the packages of the others, with one publet-graph. Publish publet-eval and publet-quantity after publet-graph and before publet-cli.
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

## Checks not run

- **`make fuzz-smoke` and `make functional`:** CI runs them on the release pull request.

## Scopes

What each judged rule's verdict depends on, hashed by `pubrules audit prepare` at the commit audited: the next release carries each verdict whose rule and scope are unchanged, and `pubrules audit --check` refuses this report if any changes before the release. Do not edit it.

```json pubrules-audit-scopes
{
 "commit": "945a614496d95aa109bca4ea85c768cb287ef450",
 "files": {
  "each:docs": {
   "README.md": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da",
   "SECURITY.md": "ae039c919cc1f6d59a6d7898ebc0ae6db86e7e33141ad4499b791705fb8b3cb9"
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
   "porcelain/src/main.rs": "f7813615a86647bdef0bc086030ab7a266fbf57936438e41ec1ad99acdda9e34",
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
   "judged_in": "0.11.0",
   "parts": {},
   "status": "carried",
   "text": "21ad1c6544cf2ecd95a74ee0d8deba405911c5ffe6f6ab2d0772ecc989179616"
  },
  "3.1": {
   "judged_in": "0.11.0",
   "parts": {
    "testdata": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "tests": "ebc9e99fb779c7fc0d83dc97863018dba105ad4d4ffac0379dade1b7d01a0265"
   },
   "status": "carried",
   "text": "035eeea65fee6f16198a13e24157401aa09d4d06b4b73d317fd8fd57baebabd0"
  },
  "3.2": {
   "judged_in": "0.11.0",
   "parts": {
    "manifest:dev-dependencies": "db9329acead744a739ba19ec0968888659d2a7c336db867dd5d90a714dfde593"
   },
   "status": "carried",
   "text": "3f5a906de8836e8dd0a8d85371e085e7f2066d02509783a40eb58e9c655f9582"
  },
  "3.3": {
   "judged_in": "0.11.0",
   "parts": {
    "manifest:dev-dependencies": "db9329acead744a739ba19ec0968888659d2a7c336db867dd5d90a714dfde593",
    "tests": "ebc9e99fb779c7fc0d83dc97863018dba105ad4d4ffac0379dade1b7d01a0265"
   },
   "status": "carried",
   "text": "0d68534cd0642375f3ec136c4474fc1c8af2b375092a2dd13d200467a9568be2"
  },
  "3.4": {
   "judged_in": "0.11.0",
   "parts": {},
   "status": "carried",
   "text": "71376b49ec2616e319b7a929ceaf1c94549cc55ab180bbf275f33732a9303b4a"
  },
  "4.1": {
   "judged_in": "0.11.0",
   "parts": {
    "fuzz": "1ce5051294ef9e0cc3850e9708b3943a0005680bf2ff103f130783bf5dbf6cd9"
   },
   "status": "carried",
   "text": "651367403b232fa539376a23d8b55530ec08c2039e9b20be9611c13a82102e3b"
  },
  "5.5": {
   "judged_in": "0.10.0",
   "parts": {
    "crate-docs": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    "readme": "c513e42700c80845fbecc93ac9ac0d20539516ed37ef9b28a483f65a4d8164da"
   },
   "status": "carried",
   "text": "bcc459163f8cd1d3eb1351cd664a8eda29d5cb1b0603ea5066da3f1ab7b97f98"
  },
  "7.1": {
   "judged_in": "0.11.0",
   "parts": {
    "manifest:dependencies": "a503c3e8f9338842ddb3b05721db1094919970fd744652775a84bbac8157e942",
    "release-json:security": "8b7b87c3ea669beb3895860ed84d48f324a453a225a93e0953ef5ab072b2a97e",
    "security": "a0d7d1c27c59440100281ae094f03f5082c7bd63f157946033c0f8a8b6b51731",
    "workflows": "0ce5f05591d5f3dc69fd230eb7e5d45658b3b729d43e34372dc48d28dbb8be9a"
   },
   "status": "carried",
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
   "judged_in": "0.11.0",
   "parts": {},
   "status": "carried",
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
   "judged_in": "0.11.0",
   "parts": {},
   "status": "carried",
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
   "judged_in": "0.11.0",
   "parts": {},
   "status": "carried",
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
