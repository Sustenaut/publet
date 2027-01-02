# publet

A reference implementation of the Publet Protocol
(`draft-schryer-publet-protocol-01`) in Rust.

The protocol defines a decentralized format and evaluation model for atomic
units of human assertion. This implementation is a set of small composable
utilities over narrow library crates, in the manner of Unix filters and
git's plumbing commands, rather than a single application.

## Getting started

```sh
./bootstrap.sh     # prepare a bare machine; idempotent
make check         # everything CI runs
make help          # available targets
```

`bootstrap.sh` needs [rustup](https://rustup.rs) and Python 3.11 or later.
Nothing else is assumed about the machine.

## Reproducibility

Builds must not depend on how any particular machine is configured.

| Concern | Mechanism |
|---|---|
| Compiler version | `rust-toolchain.toml` pins the channel and components; rustup honours it on any cargo invocation in this tree |
| Rust dependencies | `Cargo.lock` is committed |
| Python dependencies | `tests/requirements.lock` pins exact versions with sha256 hashes, installed with `--require-hashes` |
| Tool discovery | `tools/env.sh` and the `Makefile` resolve the toolchain themselves; no target depends on the caller's `PATH` |
| CI parity | `Containerfile` builds the same environment hermetically |
| Shared test setup | `pubrules.mk`, `rust-toolchain.toml` and `tests/requirements-pubrules.txt` are managed by [pubrules](https://github.com/schryer/pubrules), as in every package; `make sync-check` fails if they drift, and CI runs pubrules's `rust-ci.yml` |

Regenerate the Python lock with `make lock` after editing
`tests/requirements.txt`; it pins every platform's files. The functional
suite's binary runner, result type, common steps (`it succeeds`, `the exit
code is N`, ...) and tag markers come from pubrules's pytest plugin.

## Layout

```
crates/     library crates; dependency direction is enforced, not conventional
bin/        one thin binary per plumbing command
porcelain/  the `pub` multi-call binary
tests/      Python and Gherkin functional suite
vectors/    committed byte-level test vectors
tools/      environment resolution and the CI guards
design/     the specification and the plans for this implementation: a pubdoc project
```

`design/` is a pubdoc project, `design/project.yml`: the specification,
`design/spec/specification.md` (beside it, `DESIGN-*.md` working notes that are
not part of it), and one doc per plan (`rust-plan/`, `selfhosting-plan/`),
each a `plan.md`. The specification builds with `templates/classicthesis-typst`
and the plans with `templates/lapreprint-typst`, both this repository's own.
`./pubdoc` runs the [pubdoc](https://github.com/Sustenaut/pubdoc) release
that `requirements-pubdoc.txt` pins: `./pubdoc build design/spec` writes
`design/spec/build/general/classicthesis.pdf`, and `make design`, which CI's
functional job runs, checks the project and builds every doc. Building needs
uv, Node.js and typst. `tools/spec-audit.py` checks the specification's
internal consistency.

An approved version of a design doc is a publet signed in `design/corpus/`,
with a key of its own (not the one that signs publet's releases), and its
renders are in storage's public `publet-design` tenant: `./pubdoc approve
design/spec`, then commit `design/corpus/` and the doc's `versions/`. CI's
`make design` runs `./pubdoc verify design`, with the `pub` that
`pubrules.json`'s `ci.tools` installs. The key was made on 2026-11-19; it
lives only in `design/corpus/.publet/` on the machine that approves, is named
by `design/project.yml`'s `corpus.key`, and is backed up to Bitwarden as
`pub-signing-key-publet-design` (`pubsec signing-key backup`).

## Testing

Testing is split by what it tests, and the split is strict.

**Rust** covers unit, property, fuzz, and snapshot testing — invariants with
no user-visible surface, such as canonical decoding rules and fixed-point
arithmetic.

**Python and Gherkin** cover every functional test, invoking the binaries as
a user would. No functional test links or imports the Rust. Binaries are
resolved from `PUBLET_BIN_DIR`, so the same suite is the cross-implementation
conformance definition: another implementation sets one environment variable
and runs it unmodified.

```sh
make test          # Rust
make functional    # Python and Gherkin
```

## Cross-architecture determinism

The protocol requires that the same policy over the same snapshot yields
bit-identical results in every conformant implementation. A test that
passes on one machine says nothing about that property, so it is checked
across architectures that differ in the ways which actually break it.

```sh
make matrix            # every target
make matrix ARGS=--quick   # native and big-endian only
./tools/matrix.sh --list
```

| Target | Mode | Catches |
|---|---|---|
| `x86_64` | native | baseline |
| `s390x` | cross-build, emulated run | **byte order** — big-endian |
| `i686` | emulated image | 32-bit pointer and `usize` width |
| `aarch64` | emulated image | a second 64-bit little-endian architecture |

Big-endian coverage is the reason this exists rather than relying on CI
alone: every GitHub-hosted runner is little-endian, so an integer or length
prefix serialized with native endianness into a hash input produces
different identifiers on different machines while every hosted job passes.
The same four bytes read as `[01, 00, 00, 00]` on x86_64 and
`[00, 00, 00, 01]` on s390x.

Conversely the matrix cannot cover Windows or macOS, which no Linux
container can host. Those remain CI's job, and the line-ending behaviour of
the CID-lines protocol is the specific risk there.

Requires `podman` and `qemu-user-binfmt`:

```sh
sudo apt install podman qemu-user-binfmt
```

Targets without an official Rust image are cross-compiled natively in an
amd64 builder (`Containerfile.cross`) and only their artifacts are run under
emulation, which is far faster than emulating the compiler.

## The store

`pub-store` manages a node's local objects: what it holds, which domains it
has declared, and whether the bytes still match their identifiers.

```sh
pub-store --store=s.redb add < manifest.cbor  # store the domain manifest
pub-store --store=s.redb declare DOMAIN < cids
pub-store --store=s.redb gc                   # discard undeclared objects
pub-store --store=s.redb scan                 # re-hash everything
pub-cat   --store=s.redb CID                  # read one back
```

Three rules are enforced rather than documented:

- **Stored bytes always match their identifier**, verified on write, again
  on read, and re-hashed by `scan`.
- **A domain's membership is fixed by its manifest, not by the node's
  inventory.** `declare` requires the manifest to be held and checks that
  the supplied members hash to the snapshot root it declares. Declaring
  whatever happens to be in the store would invert the dependency, and
  nothing downstream could detect it.
- **Garbage collection never touches a declared set** -- neither its
  members nor the manifests that define them. Service within a declared set
  is unconditional, and a node that collected its own manifest would lose
  the ability to describe what it serves.

**Store-backed commands cannot be piped into one another.** The database
takes an exclusive file lock, so `pub-store list | pub-store declare`
deadlocks and says so. Redirect through a file, or produce identifiers with
a directory-backed command such as `pub-ls`.

## The `pub` command

`pub` composes claims in a local workspace and shows what they rest on.
Here a claim is written, read back with its scope, and evaluated under the
workspace's policy:

```sh
mkdir demo && cd demo
pub init
claim=$(pub compose --class=formal \
  --content="Every finite group of prime order is cyclic." \
  --scope="Finite groups, as defined in any standard algebra text.")
pub read "$claim"   # last line: [local] read from your replica; nothing was disclosed
pub why "$claim"    # result undetermined: nobody your policy weighs has evaluated it
```

Leave out `--scope` and `pub compose` refuses the claim, says why, and exits
with status 1.

The commands:

```sh
pub init [--peer=URL]       # create a workspace here
pub sync --domain=CID       # fetch a domain from a peer by delta
pub read CID                # the assertion, with the scope it was made under
pub why CID                 # its standing, and every component of it
pub get PATH [--dir=DIR]    # the current value of a fact, by its path key
pub compose --class=... --content=... --scope=... [--data=FILE] [--source=REF]
pub document --title=... --section=... --item=CID ...   # a document, from flags
pub doc MANIFEST.json       # a document, from a JSON manifest; items may carry a `view`
pub revise CID [--data=FILE] [--source=REF]   # next version + supersedes, or nothing if unchanged
pub build [DIR] [--sign]    # compile named publet sources (in a corpus: unsigned drafts only)
pub render SLUG [--check]   # run the render pipeline a publet names, once it checks out
pub publish SLUG... | --all [--with=CID] # sign, export, and record drafts; pin their accepted renderings
pub make-public CID [--yes|-n/--dry-run] [--key-file=FILE]   # publish one record whose links are published
pub make-public --verify [--json]          # check the project's list of published records, offline
pub myst SLUG --out=DIR --template=PATH   # a MyST project for a document
pub bundle --out=DIR [--dir=DIR] [--base=URL] # reading data for a theme: a JSON bundle per object and per defined name
pub corpus init [--parent=ALIAS=PATH]     # make this directory a corpus
pub corpus status | upgrade [ALIAS]       # is a parent newer than the pin; re-pin
pub corpus import                         # fill the store from the committed objects/
pub corpus attest [--attach --request=FILE --signature=HEX]  # attest the legacy objects, signed by the corpus's ML-DSA-87 key
pub corpus map [--format=mermaid|dot|json] # the publet network across corpora
pub corpus renderings [--prune]           # pinned renderings; drop inactive kept outputs
pub env build|status|path SLUG            # provision the toolchain a pipeline runs in
pub delegate --to=KEY                     # let another key continue this key's lineages
pub relate --kind=... --from=CID --to=CID --scope=...      # a relation between two objects
pub annotate --kind=... --target=CID --scope=...           # say something about an object
pub sign --generate-key --principal=... | --rotate --principal=... | --purpose=... --target=CID
pub sign --restore-key [--expect=CID] [--principal=... --created=...]  # the key of a secret put back from a backup
pub sign --prepare --purpose=... --target=CID | --attach --request=FILE --signature=HEX  # sign with a key a KMS holds
pub key new --kms=REF --public-key=FILE --principal=...    # register a key a KMS holds; no secret here
pub key succeed [--kms=REF --public-key=FILE]              # move to a new ML-DSA-87 key, local or KMS-held
pub key link --to=KEY --kms=REF --public-key=FILE [--from-retired=KEY]  # link a KMS key made on its own to this key
pub policy --root=CID[:WEIGHT]...                          # author a policy, and adopt it
pub domain --dir=DIR --label=... --bound=BYTES             # a domain's manifest and genesis generation
pub propose CID... [--basis=N]   # what has moved under these objects since the basis
pub witness DOMAIN          # the generation and log root you hold, to publish
pub --version               # the release this build is, or that it is unreleased
pub require [REQUIREMENT]   # whether this pub meets a requirement (0.2.2+, ^0.2), or the one declared here
```

Every command also takes the common options of the pub* command-line rules:
`-h`/`--help`, `-V`/`--version`, `-q`/`--quiet`, `-v`/`--verbose`,
`-d`/`--debug`, `--no-input` (never prompt), `--no-color` and `--describe`.

**Which pub a project needs.** A project states the releases of `pub` it
works with once: as the first line of a `pub-version.txt` (`0.2.2+`;
blank lines and `#` comments are skipped), or in a workspace as a `pub=`
line in `.publet/config`. A requirement is `X.Y.Z+` (that release or
later), `^X.Y` or a version prefix such as `0.2`. Before running any
command except `--version`, `help` and `require`, `pub` looks for either
in the current directory and its parents, nearest first. When this build
does not meet it, or what it finds is not a requirement, `pub` stops with
exit status 2, naming the requirement, where it was stated, and the `cargo
install` line for a release that meets it. Only regular files are read,
and only their first 4 KiB. A command this release does not have says
which release this is and how to install another. Nothing is fetched to
decide either. `PUB_IGNORE_VERSION=1` skips the check, to try another
release on purpose. Scripts can ask with `pub require 0.2.2+`.

Local-first by default: only `pub sync` contacts a peer. Every other
command works from the local workspace, or from files named on its command
line. `pub read` and `pub why` say in their output that they read locally,
and `pub sync` says what its request disclosed. The privacy properties of
reading a replica are real, and a reader who does not know which mode they
are in cannot know whether they have them.

`pub` exits with status 0 when a command succeeds and 1 when it refuses or
fails, with the reason on stderr. `pub --help` and `pub COMMAND --help`
print help on stdout and exit 0; `pub --version` prints `pub VERSION` on one
line (`pub version` says how the build was made); `pub --describe` prints
its commands as `pubcli.describe/1` JSON. It exits with status 2 when run
with no command (the help goes to stderr), for a command it does not have
(naming the nearest one); when the project needs another release of `pub`
(above); and from `pub require` when the requirement is not met, is not a
requirement, or none is given or declared.

A command that creates an object refuses one the specification calls
inadmissible, such as a dispute on a PDC concept, family or edition, with
status 1. A command that reads objects others may have written leaves such an
object out, prints `warning: dropped <CID>: <reason>` to stderr, and goes on
with status 0 (specification Section 5.2).

`pub why` and `pub-index` count only evidence its author signed: an
annotation, trust edge or dispute without a valid signature by the key it
names is left out and named on stderr (specification Section 4.4). Sign your
own with `pub sign --purpose=authored --target=CID`, or by publishing it.
`pub read` shows whether an object's author signed it, and each object in what
`pub bundle` writes carries a `signature` of `verified`, `missing`, `invalid` or
`not-applicable`, so a page can say whether it counts.

`pub why` never reduces a standing to a badge. It shows the weights, the
divergence factor, the threshold, the reproduction counts against the
replication floor, and a sentence naming which rule produced the outcome --
because "accepted" alone does not say whether that rests on replication or
on agreement, and those are not the same claim.

`pub compose` requires `--scope`. An assertion that states its own validity
conditions does not drift; one that does not is a different assertion every
time it is read.

Gathering and rendering are separate. A claim about a set of values keeps
its one-sentence `content` and carries the values in `data` -- a table of
typed columns, or a file stored as a blob -- with `--source` naming where
they were read from: a file at a commit, a warehouse query, an export, or
another claim, which then also becomes a dependency. How to show the values
is a `view` on the document item citing them, so the same data can be a
table in one document and a chart in another; the rendering itself is never
stored. `pub revise` publishes a new version only when something changed,
so a build that re-gathers the same inputs leaves the lineage alone.

People link by name and objects link by identifier. `pub build` reads one
`publet.json` per publet, each referring to the others by a short slug
(`tool.typst`, `tool.typst#identity`, `#usage`), publishes children before
the parents whose identifiers cover theirs, files each publet's Section 9.1
tag on its lineage's genesis, and writes `publets.lock`, the one place a
slug and an identifier appear side by side. **No slug enters any object**:
a name written into an object's bytes could never be withdrawn, which is
the namespace-capture problem Section 9.1 exists to avoid. Unchanged
sources publish nothing, and nothing is stored unless the whole tree is
admissible. Every source carries `created`, the UTC time its objects are
dated (a claim may carry its own): a rebuild then makes the same objects,
and a source without one is refused, by name.

A publet names how it is rendered: its `Colophon` cites a render-pipeline
publet whose steps are procedural claims carrying the commands to run, each
depending on the identity claim of every program it runs -- name, version,
and how to check it -- and those publets cite wrapper publets for the
external documentation of each tool. `pub render` runs nothing until every
object in the pipeline is signed by a key the policy trusts, every program
reports the version its claim states, and every repository file the
pipeline cites still hashes to its blob; a failure names the publet that
disagrees with the machine. Commands run without a shell. Every rendered
reference reads `Title [TAG] — identifier`: the name to read, and the
identifier to check, because a name alone can be captured. This
repository's own publets and their render pipeline are under
`corpus/publets/`; the general toolchain publets they build on are in
`publet-corpus`.

**Corpora.** A corpus is a workspace whose objects form a Section 14.1
domain: `corpus.json` names it and its parents, `publets/` holds its
sources, and `pub build` there exports every object to `objects/` -- the
committed form -- and advances the corpus's generation whenever its
membership changes. A project corpus names a more general parent's publet as
`alias:slug` (never by a bare slug a parent could later shadow), is pinned
to the parent generation it built against, and copies in what it reaches at
identical identifiers, so it stands alone. `pub corpus status` says when a
parent has moved on; upgrading is the child's choice. Each corpus has its
own key; a parent hands curation of a lineage to a child's key with
`pub delegate`, without which the child's new versions are proposals
(Sections 6, 10.6). This repository's own publets live in `corpus/`, built
on `publet-corpus`.

**A fresh checkout needs only the key.** `objects/` is the corpus; the
store in `.publet/` is a cache of it. Every corpus command first adds to
the store each committed object it lacks, after checking that the file
hashes to the identifier it is named by, and refuses, naming the file, one
that does not. So a clone holding only `.publet/signing.key` and the
`author` line of `.publet/config` builds and publishes exactly what the
checkout that made the objects would, and a release job needs no copy of
anyone's store. Import never writes to `objects/`, and leaves out what
`.draft-discards` lists. `pub corpus import` runs the same step on its own
and reports what it added. Opening a corpus, even for `pub read`, may
so write to the store, and never to anything else. A parent is read from
its own `objects/` and must be checked out where `corpus.json` says.

**Build freely, publish deliberately.** In a corpus, `pub build` and
`pub render` are a workshop: drafts are unsigned, stay in the workspace,
and leave no history, so experimenting costs nothing. `pub publish` is the
one act that records anything: it signs and exports the named publets (and
any draft they need), advances the generation, and pins the accepted
rendering -- document, pipeline, exact toolchain, output identifiers -- as
a `settled` annotation, keeping the output as a blob. Publishing a
rendering identical to the one already pinned files nothing. Documents
cite their pipeline by lineage and pipelines state version constraints
(`requires`) against tool lineages (`~ref`), so a tool upgrade revises the
tool's identity claim and nothing else. What leaves is what is published
and what it reaches -- the keys that signed it, a key's succession, the
signatures over it. Anything else in the workspace's local store, such as an
edit published on a branch since dropped or an annotation made by hand,
stays local and is listed. `pub publish --with=CID` publishes such an object.

**Making a record public.** Signing says who vouches for a record; it does
not make the record public. A project keeps everything it signs in a
private storage tenant and what it publishes in a public one, both named in
the `publishing` block of its `pubrules.json` (version 1, which publet owns):
`tenants` (one `{"name", "private": true}`, one `{"name", "private":
false}`), `publishers` (the key objects allowed to sign a published record),
`objects` and `blobs` (where its signed records and their files are on the
machine), `list` (default `published.json`), `carried` (default
`published/objects`) and `elsewhere` (other corpora whose public files count
as published: `{"url", "objects"}`). `pub make-public CID` publishes one
record, and only once every record it links to directly is published:
`depends`, `evidence` naming a claim or a blob, a document's items, a
relation's `from` and `to`, an annotation's `target`, and the blob a
claim's `data` names (`basis`, external evidence and a claim's `medium`,
which may be the paper itself, never block). A blob
goes public under its identifier's name with its type's extension
(`pub_sha2-256_<…>.pdf`), as an object goes under its identifier's, so
either is found from the CID that cites it. It names any link that is not, and stops; otherwise
it shows what becomes public (the record, its signatures, its author's key
object, a document's renders), asks, and writes a signed `published`
annotation (Section 7.1), adds the record to the list and carries the
objects in the checkout, for a pull request. `pub make-public --verify`
checks that list from the checkout alone, as CI does: each carried file
against its name, each `published` annotation signed by a listed publisher,
and every link published earlier in the list; a link the list does not
settle is printed, with its addresses in the public tenants, for the caller
to look up. Exit codes follow the pub* command-line rules (0, 1, 2, 65, 66,
77, 78).

**Environments.** A pipeline names the environment it runs in: a publet
listing its **host requirements** (what the machine must already have to
bootstrap it, such as cargo, npm, node, curl) and the steps that provision
the pinned toolchain -- tools, packages, fonts -- into
`~/.cache/publet/env/<identifier>/`, with every download checked against
the identifier it is pinned to. `pub env build` provisions it once;
`pub render` then runs only what it holds, so the output depends on the
publet, not on the machine. Environments are keyed by toolchain, not by
document, so a handful serve everything. `pub env path` prints the
directory, for using the same tools by hand. A container image pinned by
digest is noted as a future way to provide an environment -- for a deployed
service -- and is not built.

`pub propose` takes the generation the objects were composed against
(`--basis=N`, by default the head generation the workspace holds), and
reports the three ways that can be stale. It sends and stores nothing. The
three ways: the target already has another successor, a
dependency has been superseded, or a dispute answers a resolved question.
None of them is a refusal. Nothing here is overwritten, so a stale basis
cannot clobber anything -- it is disclosed, not enforced.

## Security

Report a vulnerability privately through the repository's Security tab.
[`SECURITY.md`](SECURITY.md) says how, and describes what is checked: RustSec
advisories and supply-chain audits on every change, and a record of those
checks signed into every release.

## Versions and releases

A release of `pub` and the plumbing commands is a **version of a publet**:
the package publet `pkg.publet-cli` [PKG-PUBCLI-10-2026] in `corpus/`. Its
`identity` claim states the version, the `vX.Y.Z` tag, and the commit; its
`release` claim lists what changed. The publet's lineage is the release
history, and `CHANGELOG.md` is generated from it.

Every crate is released on a version track of its own, so a release of one
crate never bumps another. `publet-cli` (the `pub` porcelain) keeps the
`vX.Y.Z` tags; every other crate has its own package publet, changelog
beside its manifest, and tags `NAME-vX.Y.Z`:

| Crate | Package publet | Tag |
|---|---|---|
| `publet-core`: objects, canonical CBOR, identifiers, signatures | `pkg.publet-core` [PKG-PUBCOR-10-2026] | `publet-core-vX.Y.Z` |
| `publet-algorithms`: the generic algorithms, nothing publet-specific | `pkg.publet-algorithms` [PKG-PUBALG-10-2026] | `publet-algorithms-vX.Y.Z` |
| the eight other libraries in `crates/` | `pkg.NAME`, tags `PKG-PUB…-12-2026` | `NAME-vX.Y.Z` |
| the 26 plumbing programs in `bin/` | `pkg.pub-NAME`, tags `PKG-TOO…-12-2026` | `pub-NAME-vX.Y.Z` |

The workspace pins the versions it uses, once, in `[workspace.dependencies]`.
A change to a crate is recorded for that crate by
`pubrel add --package NAME CATEGORY "what changed"`; a change to the root
`Cargo.toml` or `Cargo.lock` is recorded for `publet-cli`, which ships them.
`tools/check-deps.py` (`make guard-deps`) enforces the layout: no crate
inherits a workspace version, each is a package in `release.json`, a
library depends only on lower libraries, and a program builds on libraries
only, never on another program or on the porcelain.

The crates other than `publet-cli`, `publet-core` and `publet-algorithms`
start at 0.6.2, the first version after the last release made together
(0.6.1; every name is already on crates.io at that version). Their first
release is 0.6.2 whatever its category, and is made once something other
than an `internal` change is recorded for them; from then on the category
drives the bump. Their API check (`semver-checks`) is asked for before that
first release and starts after it, because there is no per-crate baseline tag
to check against before it. Their place in `pubrules.json`'s `published` list
comes with that first release.

`Cargo.toml` and `Cargo.lock` are in `publet-cli`'s `code` and in no other
package's: the lock is the porcelain's binary, so a dependency bump
records against the porcelain only. Do not add them to every package.

The version follows mechanically from what changed since the last release:

| Category | Meaning | From 1.0.0 | Below 1.0.0 |
|---|---|---|---|
| `changed`, `removed` | an already-published interface changed: commands, flags, output, exit codes, file formats, object shapes | major | minor |
| `added` | a new feature | minor | patch |
| `fixed`, `security` | the same functionality | patch | patch |
| `internal` | code changed, and nothing users run did | none | none |

This is Cargo's convention. Below 1.0.0, `y` in `0.y.z` is the breaking
part, so an addition takes `0.2.1` to `0.2.2`, and a change to an
interface takes it to `0.3.0`.

Every pull request that changes code adds a row to
`corpus/publets/pkg.publet-cli/unreleased.json` -- unpublished workshop
data, like a draft -- and CI refuses one that does not. `make release-pr`
moves those rows into the package publet, sets the version the categories
require, publishes the package publet with your key, and opens a release
pull request; CI checks the bump is the one the changes require. Merging
it tags `vX.Y.Z` and creates the GitHub release.

The rules, the release commands, and the CI workflow are
[`pubrel`](https://github.com/schryer/pubrel)'s, shared by every package;
`release.json` tells it where this package's corpus, manifest and code are.
Cutting a release needs `pubrel` and a released `pub` installed:

```sh
cargo install --locked pubrel
```

Install a published version -- from git, until the workspace's crates are
published on crates.io:

```sh
cargo install --locked --git https://github.com/Sustenaut/publet --tag v0.2.0 publet-cli
```

Or download it: from 0.4.0, each release carries a static `pub` for
x86-64 Linux, `pub-X.Y.Z-x86_64-unknown-linux-musl.tar.gz`, and its
`.sha256`, which `.github/workflows/binaries.yml` builds at the tag once
main has released it (and attaches to an earlier release when run by hand
with its tag). Pin the sha256 where you download it, as a CI runner that
drives `pub` should:

```sh
curl -fsSLO https://github.com/Sustenaut/publet/releases/download/v0.4.0/pub-0.4.0-x86_64-unknown-linux-musl.tar.gz
echo "<pinned sha256>  pub-0.4.0-x86_64-unknown-linux-musl.tar.gz" | sha256sum -c -
tar -xzf pub-0.4.0-x86_64-unknown-linux-musl.tar.gz pub
```

That installs `pub`. Each plumbing command is a package of its own under
`bin/`, named as the command is (`pub-sync`, `pub-verify`, ...), and is
installed the same way with its name in place of `publet-cli`.

A backup of a signing key holds its secret alone. Put back in
`.publet/signing.key`, `pub sign --restore-key --expect=CID` makes `author`
name the key again: from the key object a corpus commits in `objects/` at
its first publish, once the secret is shown to be that key's, with no other
setting. Before the first publish nothing committed describes the key, so
the object is rebuilt from the secret and the settings it was made with:
`--principal`, `--label` if one was given, and `--created`, the instant the
key was made at, and it must come out as CID. A key made by pub 0.4.1 or
earlier without `--created` was made at `--created=2026-09-16T00:00:00Z`.

New keys are ML-DSA-87. A workspace that still signs with an Ed25519 key
(a `.publet/signing.key` of bare hex) keeps working: `pub sign --target`
and `pub make-public` warn that the key is legacy, and `pub build` and
`pub publish` sign without a word. To move a release corpus to a key Cloud KMS holds, run
`pub key succeed --kms=REF --public-key=FILE` in it: the current key signs
the rotation at once, and the release engine attaches the new key's own
half with `pub sign --prepare` and `pub sign --attach`, the KMS signing the
request's mu. Succeeding a key a KMS already holds is not supported yet.

A workspace whose key a KMS holds signs everything else, such as `pub build
--sign`, `pub publish`, `pub domain` and `pub make-public`, through
`PUB_SIGNER`, which must be the absolute path of a program. For each signature,
pub writes the request `pub sign --prepare` would print to the program's stdin,
with one more field, `target`, the object's canonical bytes in base64, so the
signer can check what it is asked to sign, and reads the signature, in hexadecimal, from its stdout. It keeps the
signature only once it verifies against the key and the object. A release
Job's program asks the convergence engine, which signs with the approver's
key. Without `PUB_SIGNER`, those commands fail and say how to set it.

Ed25519 signatures are legacy (spec Section 15). `pub corpus attest`, run
in a corpus whose key is ML-DSA-87, lists every legacy object it commits
with the sha2-384 digest of its bytes, in chunks one signature seals. A
reader names the keys it trusts to attest in its own workspace,
`attest-trust=KEY[,KEY...]` in `.publet/config`, never taken from the
corpus. With that set, `pub read` and `pub bundle` count a legacy signature
only when a trusted attestation covers it (`unattested` otherwise),
whatever the date. With it unset, and for `pub read --dir` and `pub bundle
--dir`, they count it until 2027-03-31, showing it as `legacy (not yet
attested)`, and not after: from 2027-04-01 it reads as `unattested`, so a
corpus holding legacy objects must then name an attester to its readers.
`pub why` counts evidence the same way. "Today" is the date `PUB_CREATED`
pins, when set.

The keys and signatures pub makes are dated when they are made, in UTC to
the second: `created` is the signer's claim of when it signed (Section
4.3). So is what `pub compose`, `annotate`, `relate`, `revise`, `document`,
`policy` and `domain` author. `--created=` dates one otherwise, and
`PUB_CREATED` in the environment pins every one, for tests and reproducible
runs. `pub build` and `pub doc` still date a source that names no `created`
at 2026-09-12T00:00:00Z, so that rebuilding it gives the same identifiers. A rebuild
signs only what its key has not signed yet, so a second `pub build --sign`
or `pub publish` of unchanged sources makes no new signatures.

`pub --version` prints `pub X.Y.Z` and the package publet's identifier only
for a clean build at that release's tag; any other build reports itself as
unreleased, so a render pipeline requiring a released `pub` (`requires
^0.1`) cannot be satisfied by a development build.

**What a release promises.** The interface a version number speaks for is:

- the commands and their flags, listed above and in each plumbing
  command's usage message;
- exit codes: the pub* command-line rules' table (Sustenaut/pubcli's
  RULES.md), as `publet_args::Code` gives it to every program; `pub`'s
  are under "The `pub` command", the plumbing's in conformance/README.md;
- `--describe`, each program's options and commands as `pubcli.describe/1`;
- output meant for scripts: `pub read --json`, `pub corpus map
  --format=json`, the files `pub bundle` writes, and what the plumbing
  commands print to stdout;
- the files read and written: `.publet/config` (with its `pub=`
  requirement), `pub-version.txt`, `corpus.json`, `publet.json` sources,
  document manifests, `publets.lock` and `corpus.lock`;
- environment variables: `PUB_IGNORE_VERSION`, and `PUB_SIGNER` with what
  its program reads on stdin (the request `pub sign --prepare` prints, plus
  `target`) and writes on stdout (the signature, hexadecimal).

A change to any of them is recorded as `changed` or `removed`.

**Minimum Rust version.** `pub` and the plumbing commands need Rust 1.98 or
later, the workspace's `rust-version`. `rust-toolchain.toml` pins 1.98.1,
so cargo uses that in this tree unless a toolchain is named. The minimum
may rise in a release that bumps the second number of the version (`y` in
`x.y.z` and in `0.y.z`), and never in one that bumps only the third.

## Serving and syncing

```sh
pub-serve --store=s.redb --bind=127.0.0.1:8787
pub-sync  --peer=http://host:8787 --domain=CID --store=replica.redb
```

**A sync carries a domain identifier and at most two integers.** The first
one takes in the whole domain, and each later one asks for what came after
the generation held. It carries
nothing else about what the client holds, and there is no endpoint that accepts
such a list. `have`/`want` negotiation would let a peer compute a smaller
transfer at the cost of learning what the reader has been working with,
which forfeits most of what local-first operation provides. The route table
is the conformance surface, and a test asserts over it.

The peer need not be trusted. `pub-sync` and `pub sync` replay the domain's
generation records, from the genesis its manifest commits to, and store
nothing unless every membership root is the one declared, every member is there
and nothing else came. The publisher is the author of the manifest, which the
domain's identifier commits to. The identifier commits to the membership the
manifest names too, so the records up to that one need no signature, and an
unsigned one is taken in with a warning. A later record needs the publisher's
signature, or that of a key that continues it by rotation or by a key link, on itself or on a
record after it. Any other is refused, and so is a signature that does not
verify, or a record left unsigned after a signed one. So a peer cannot add to a
domain, and leaving the signatures out gains it nothing. It can still
leave out the newest records, which only another source shows. `pub build` holds
a parent corpus to the same rule. `--proxy=URL`
routes through an anonymizing transport: which domains a reader follows is
visible to whoever serves them, and a proxy is what separates that from who
they are.

A peer that stops answering is given up on after a minute, and one that sends
more than 256 MiB in one answer is refused. `--max-pack=BYTES` changes the
second, for a domain larger than that. `pub-sync --declare` also declares the
domain it took in, so that `pub-serve` on the same store serves it.

## Optional layers

Three areas of the specification are optional, and each is optional in the
strong sense: the workspace builds, and the whole suite passes, with the
code removed.

```sh
pub-settle --prohibitions                  # what settlement may never reach
pub-settle --bounty=b.cbor                 # read one, or refuse to
pub-person --scheme=ID... --schemes        # what this build carries
pub-ann --dir=D --assumptions-by=CID       # who has staked standing on whom
pub-ann --dir=D --triage-of=CID            # what a model said, and nothing more
```

**Settlement holds money and no authority.** This implementation ships the
null ledger only, so `pub-settle --settle=` always refuses and says why.
`conformance/verify-optional.sh` deletes the crate and its binary, rebuilds,
and runs the suite -- because "settlement is optional" is worth exactly as
much as the test that removes it.

**Personhood is never required to publish.** It bounds keys per person
within a scope and decides nothing else. This implementation ships no real
scheme: `pub-person` carries two demonstration schemes that perform no
cryptography, named `demo-` so nothing reaches for one by accident. What
they exist to demonstrate is that fewer than two schemes is not conformant,
and that a nullifier is unique within its scope and unlinkable across
scopes.

**Assumption and triage bear on the graph without authority in it.** An
assumption records two keys and a basis -- never who holds the assumed key,
because writing that down manufactures a compellable artifact where none
existed. A triage annotation is read by `pub-ann` and by nothing that
computes: adding one leaves every standing byte-identical.

`pub-lint` reports the Section 5.7 authoring tests: compound assertions,
several quantities, anaphora pointing outside the publet, contested terms
left out of `depends`. Findings are warnings; a flagged publet is valid. It
will never merge two publets for you. Whether two phrasings assert the same
thing is a claim, and a claim is made by signing it -- so the lint crate
takes one publet's text and has no second one to compare against.

## Conformance

The Gherkin suite is the conformance definition, not a description of this
implementation. Another implementation points one environment variable at
its own binaries and runs it unmodified:

```sh
PUBLET_BIN_DIR=/path/to/binaries pytest tests/ -m conformance
```

`conformance/COVERAGE.md` maps every section of the specification containing
normative language to the scenarios exercising it, and lists the sections
with none. The gaps are published rather than hidden.

A `Rule` in a feature says what one module promises, and its tag names that
module: `@rule:publet-core.sig.one-purpose`. `make rules` runs the suite on a
build that records which function each scenario ran, and fails if a rule's
scenarios never reach the module it names. After it, `make retest` runs the
scenarios of what has changed since. `pubdep rules` lists the rules.

`conformance/verify-suite.sh` breaks one specification rule at a time,
rebuilds, and asserts the suite notices. A suite never shown to fail is not
evidence of anything -- and this is how three generation scenarios were
found to be placeholders rather than tests.

`conformance/verify-optional.sh` removes the settlement crate and its
binary and runs everything else, which is what makes the optionality in
Section 12.1 a fact about the code rather than a sentence about it.

## Proofs

`proofs/` holds a Lean specification of two rules everything else rests on,
that an item has one canonical head and that a signature is for one purpose
and target, with their proofs. `make proofs` checks them, and that
`publet-core` answers as the specification does
([proofs/README.md](proofs/README.md)).

## Guards

Four project rules are checked mechanically rather than trusted to review,
because each fails silently in production:

- **`make guard-floats`** — floating point is forbidden in the crates that
  compute hashes and weights. Bit-identical evaluation across
  implementations is a protocol requirement and floats cannot provide it.
  The clippy lint catches arithmetic; this catches the types, including in
  signatures where no arithmetic appears yet.
- **`make guard-deps`** — the evaluation crate may not reach a store, a
  socket, a clock, or a random source, at any depth. Evaluation must be a
  pure function of its inputs.
- **`make guard-eval`** — the evaluation vectors' output is recorded in
  `vectors/eval/DIGEST`. Two implementations must return the same standing
  for the same inputs, so a change to what this one returns is a change to
  the protocol, not a refactor. A deliberate change re-records the digest
  in the same commit as the rule that caused it. The cross-architecture
  matrix compares against this value too: four architectures agreeing with
  each other would not notice all four drifting together, and they share
  the source.
- **`make lint`** — clippy with warnings as errors, including denied
  `unwrap`, `expect`, and `panic` outside tests.

## Status

All phases of the implementation plan are implemented, including the
optional layers. Every section of the specification containing normative
language has at least one scenario exercising it; `conformance/COVERAGE.md`
is the current map and is regenerated by `make spec-coverage`.

## Licence

Apache-2.0.
