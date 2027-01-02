# Security

## Reporting a vulnerability

Report it privately through GitHub:
**[report a vulnerability](https://github.com/Sustenaut/publet/security/advisories/new)**
(the repository's Security tab, "Report a vulnerability"). Please don't open a
public issue for it.

Say what is affected (which package and version, which command or function),
how to reproduce it, and what an attacker could do. You'll get a reply in the
advisory, and the fix is credited to you unless you'd rather not be named.

## Supported versions

Fixes go into the next release of each package:

| Package | Releases | Tags |
|---|---|---|
| `publet-cli` (the `pub` command and the plumbing tools) | the latest | `vX.Y.Z` |
| `publet-core` | the latest | `publet-core-vX.Y.Z` |
| `publet-algorithms` | the latest | `publet-algorithms-vX.Y.Z` |
| `publet-graph` | the latest 0.7.x | `publet-graph-vX.Y.Z` |
| `publet-lint` | the latest 0.6.x | `publet-lint-vX.Y.Z` |
| `publet-domain` | the latest 0.7.x | `publet-domain-vX.Y.Z` |
| `publet-store` | the latest 0.6.x | `publet-store-vX.Y.Z` |
| `publet-net` | the latest 0.8.x | `publet-net-vX.Y.Z` |

Below 1.0 there are no backports. A security fix is released as the next
version of the package that needs it.

## What is checked, and how you can tell

**On every pull request and push to `main`, CI runs:**

- `cargo deny check`. It fails on any crate in the dependency tree that has a
  RustSec advisory: known vulnerabilities, crates marked unmaintained or
  unsound, and yanked releases. An advisory can be ignored only by naming it
  in `deny.toml` with the reason. It also restricts dependencies to crates.io
  and to permissive licences (`deny.toml`).
- `cargo vet`. Every dependency must be covered by an audit imported from
  Mozilla, Google, the Bytecode Alliance, Zcash, ISRG, Embark Studios or
  this project's `pubunit` repository, by a trusted publisher, or by an
  exemption that records the evidence that does exist (`supply-chain/`).
- OSV-Scanner, over every committed lockfile, against the OSV database.
- A check that each published crate's `SUPPLY-CHAIN.md` is current.

**Every night, CI runs** `cargo deny check`, `cargo vet` and OSV-Scanner
again on `main`, so an advisory published after a change is reported the
next day.

**In each published crate:** `SUPPLY-CHAIN.md` lists every dependency, says
whether it runs code at build time, and says how its code is vouched for. It
ships in the crate package, so it describes exactly what you install. See
[publet-core](https://github.com/Sustenaut/publet/blob/main/crates/publet-core/SUPPLY-CHAIN.md),
[publet-algorithms](https://github.com/Sustenaut/publet/blob/main/crates/publet-algorithms/SUPPLY-CHAIN.md),
[publet-graph](https://github.com/Sustenaut/publet/blob/main/crates/publet-graph/SUPPLY-CHAIN.md),
[publet-lint](https://github.com/Sustenaut/publet/blob/main/crates/publet-lint/SUPPLY-CHAIN.md),
[publet-domain](https://github.com/Sustenaut/publet/blob/main/crates/publet-domain/SUPPLY-CHAIN.md),
[publet-store](https://github.com/Sustenaut/publet/blob/main/crates/publet-store/SUPPLY-CHAIN.md) and
[publet-net](https://github.com/Sustenaut/publet/blob/main/crates/publet-net/SUPPLY-CHAIN.md).

**In every release:** the checks above run again before the release is cut,
and the release is not cut if one fails. What ran is recorded as a `security`
claim in the release's package publet (`pkg.<package>` in `corpus/`), signed
with the release's key. It records each command, its tool and version, and
the tool's summary, together with the RustSec database revision checked
against and the audit sets imported. The changelog and the GitHub release
list the same record. pubrel refuses to tag a release whose record is
missing or unsigned.

**In the code:** every crate in the workspace forbids `unsafe`
(`unsafe_code = "forbid"` in `Cargo.toml`).

**Fuzzing:** these parts of the code that read untrusted input are fuzzed on
every change (`fuzz/`): the canonical CBOR decoder, object parsing,
identifier parsing, a definition's `defines` (families and editions), a
domain's generation records, their signatures, manifests and witnesses, the
stream of objects that `pub sync` and `pub-sync` read from a peer, a peer's
proof that an object is in a domain, Merkle log proof checking, and signature checking by both algorithms, with
attaching a signature to a prepared request. pubsign, which publet calls for
ML-DSA-87, fuzzes the algorithm itself. publet's target reaches the purpose
check, the signed message and the target check around it. One reader of
untrusted input has no fuzz target yet: the attestation reader
(`publet_graph::attest::Attested::read`). Each run first replays every input
that once found a bug (`fuzz/regressions/`). Fuzzing found
five bugs, all fixed with regression tests: four before the first
crates.io release, and one in 0.3.0:

- `null` written in a two-byte form was accepted, so an object could have
  two encodings, and two identifiers.
- Base32 padding bits in an identifier were not checked, so one identifier
  could be spelled many ways.
- A SHA-384 identifier with one spare base32 character of zeros after
  its digest was accepted: a second spelling of the same identifier.
- A Merkle proof claiming a log of more than 2^63 entries made the verifier
  loop forever.
- A consistency proof between sizes above 2^63 made the verifier panic
  where integer overflow is checked, as it is in `pub`'s release builds.

**Test vectors:** each published crate checks itself against values from
independent sources (`testdata/`): RFC 8032 keys, the Certificate
Transparency project's RFC 6962 roots, and signatures and hashes from other
implementations. Two other implementations are compared in the tests too:
`ciborium` for CBOR and `ct-merkle` for RFC 6962.

## What is not yet done

- Not every dependency of the published crates has an audit. The exemptions,
  and the evidence for each, are listed in each crate's `SUPPLY-CHAIN.md`.
