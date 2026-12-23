"""Steps for `pub corpus attest` and the `attest-trust` reader setting.

The corpus starts as every corpus made before ML-DSA-87 did: its key is
Ed25519 (a secret of bare hex, its key object rebuilt with
`pub sign --restore-key`), and what it published is signed with it. The KMS
is a stand-in: Python's cryptography holds an ML-DSA-87 key and signs the mu
a request carries, as Cloud KMS signs `digest.externalMu`.
"""

from __future__ import annotations

import hashlib
import json
import shutil
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey
from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import cid_of, decode, kind_of

scenarios("../features/porcelain/attest.feature")

KEY_REF = ("projects/p/locations/europe-north1/keyRings/release-keys/"
           "cryptoKeys/release-demo-schryer/cryptoKeyVersions/1")


def _tool(slug: str) -> dict:
    return {
        "slug": slug, "tag": "TOOL-TOOLXX-10-2026", "title": f"Tool {slug}",
        "claims": {"identity": {
            "class": "archival", "scope": "the test",
            "content": f"{slug} 1.0 is the tool.",
            "sources": ["https://example.org/x"]}},
        "sections": [{"heading": "Identity", "items": [{"ref": "#identity"}]}],
    }


def _mu(public_key: bytes, message: bytes) -> bytes:
    """FIPS 204's external mu, with the empty context."""
    tr = hashlib.shake_256(public_key).digest(64)
    return hashlib.shake_256(tr + b"\x00\x00" + message).digest(64)


class Corpus:
    def __init__(self, runner):
        self.runner = runner
        self.root = runner.cwd / "demo"
        self.reader = runner.cwd / "reader"

    def pub(self, *args: str, cwd: Path | None = None):
        return self.runner.run("pub", *args, cwd=cwd or self.root)

    def ok(self, *args: str, cwd: Path | None = None) -> str:
        proc = self.pub(*args, cwd=cwd)
        assert proc.returncode == 0, proc.stdout + proc.stderr
        return proc.stdout

    def config(self) -> dict[str, str]:
        lines = (self.root / ".publet" / "config").read_text().splitlines()
        return dict(line.split("=", 1) for line in lines if "=" in line)

    def lock(self) -> dict:
        return json.loads((self.root / "corpus.lock").read_text())

    def objects(self) -> dict[str, bytes]:
        return {p.stem.replace("_", ":"): p.read_bytes()
                for p in (self.root / "objects").glob("*.cbor")}

    def chunks(self) -> list[Path]:
        return sorted(p for p in (self.root / "objects").glob("*.cbor")
                      if kind_of(p.read_bytes()) == "attestation.chunk")


# --- Given -----------------------------------------------------------------

@given(parsers.parse('a corpus "{name}" whose legacy Ed25519 key published the publet "{slug}"'),
       target_fixture="corpus")
def legacy_corpus(runner, name: str, slug: str) -> Corpus:
    c = Corpus(runner)
    c.root.mkdir()
    c.ok("corpus", "init", f"--name={name}")
    made = runner.run("pub-sign", "--generate-key", "--legacy")
    assert made.returncode == 0, made.stderr
    secret = dict(line.split(" ", 1) for line in made.stdout.splitlines())["secret"]
    (c.root / ".publet" / "signing.key").write_text(secret.strip() + "\n")
    c.ok("sign", "--restore-key", "--principal=human", "--created=2026-01-01T00:00:00Z")
    c.old = c.config()["author"]
    c.ok("policy", f"--root={c.old}")
    path = c.root / "publets" / slug / "publet.json"
    path.parent.mkdir(parents=True)
    path.write_text(json.dumps({"created": "2026-09-12T00:00:00Z", **_tool(slug)}, indent=2))
    c.ok("build")
    c.ok("publish", "--all")
    c.generation = c.lock().get("generation")
    c.target = next(r["cid"] for r in c.lock()["publets"] if r["slug"] == slug)
    return c


@given("the corpus moves to an ML-DSA-87 key")
def succeed_local(corpus):
    corpus.ok("key", "succeed", "--principal=human")
    corpus.new = corpus.config()["author"]


@given("the corpus moves to an ML-DSA-87 key and attests its objects")
@when("the corpus moves to an ML-DSA-87 key and attests its objects")
def succeed_and_attest(corpus):
    succeed_local(corpus)
    corpus.attested = corpus.ok("corpus", "attest")


@given("the corpus moves to an ML-DSA-87 key a KMS holds")
def succeed_kms(corpus):
    corpus.kms = MLDSA87PrivateKey.generate()
    (corpus.root / "kms.pub").write_bytes(corpus.kms.public_key().public_bytes_raw())
    corpus.ok("key", "succeed", f"--kms={KEY_REF}", "--public-key=kms.pub", "--principal=organization")
    corpus.new = corpus.config()["author"]


def _reader(corpus, trust: str, missing: bool = False, altered: bool = False):
    """A clone of the corpus as a reader has it: every committed file, and a
    workspace of its own that names whom it trusts to attest."""
    reader = corpus.reader
    shutil.copytree(corpus.root, reader, ignore=shutil.ignore_patterns(".publet"))
    (reader / ".publet").mkdir()
    (reader / ".publet" / "config").write_text(f"attest-trust={trust}\n")
    chunk = reader / "objects" / corpus.chunks()[0].name if missing or altered else None
    if missing:
        chunk.unlink()
    if altered:
        data = bytearray(chunk.read_bytes())
        data[-1] ^= 0x01
        chunk.write_bytes(bytes(data))
        return
    corpus.ok("corpus", "import", cwd=reader)


@given("a reader checkout of the corpus that trusts the corpus's new key")
def reader_trusting(corpus):
    _reader(corpus, corpus.new)


@given("a reader checkout of the corpus that trusts only another key")
def reader_other(corpus):
    _reader(corpus, corpus.old)


@given("a reader checkout of the corpus that trusts the corpus's new key, missing one chunk")
def reader_missing(corpus):
    _reader(corpus, corpus.new, missing=True)


@given("a reader checkout of the corpus whose first chunk was altered in place")
def reader_altered(corpus):
    _reader(corpus, corpus.new, altered=True)


@given("the corpus trusts its new key to attest")
def corpus_trusts(corpus):
    config = corpus.root / ".publet" / "config"
    config.write_text(config.read_text() + f"attest-trust={corpus.new}\n")


@given(parsers.parse('the reader checkout\'s corpus is renamed "{name}"'))
def rename_reader(corpus, name: str):
    path = corpus.reader / "corpus.json"
    config = json.loads(path.read_text())
    config["name"] = name
    path.write_text(json.dumps(config, indent=2))


def _child(corpus, name: str, trust: str | None) -> None:
    """A child corpus of the corpus, in a sibling directory, whose own
    workspace names whom it trusts to attest, if anyone."""
    corpus.child = corpus.runner.cwd / name
    corpus.child.mkdir()
    corpus.ok("corpus", "init", f"--name={name}", f"--parent=base=../{corpus.root.name}",
              cwd=corpus.child)
    if trust is not None:
        config = corpus.child / ".publet" / "config"
        config.write_text((config.read_text() if config.exists() else "") + f"attest-trust={trust}\n")


@given(parsers.parse('a child corpus "{name}" of the corpus'))
def child_untrusting(corpus, name: str):
    _child(corpus, name, None)


@given(parsers.parse('a child corpus "{name}" of the corpus that trusts the corpus\'s new key'))
def child_trusting(corpus, name: str):
    _child(corpus, name, corpus.new)


# --- When ------------------------------------------------------------------

@when("I read the publet's claim in the corpus")
def read_in_corpus(runner, corpus):
    runner.act("pub", "read", corpus.target, cwd=corpus.root)


@when(parsers.parse("I read the publet's claim in the corpus on {day}"))
def read_in_corpus_on(runner, corpus, monkeypatch, day: str):
    # `pub` reads today's date as it dates what it makes: $PUB_CREATED pins it.
    monkeypatch.setenv("PUB_CREATED", f"{day}T12:00:00Z")
    runner.act("pub", "read", corpus.target, cwd=corpus.root)


@when("I read the publet's claim in the reader checkout")
def read_in_reader(runner, corpus):
    runner.act("pub", "read", corpus.target, cwd=corpus.reader)


@when(parsers.parse("I read the publet's claim from the corpus's objects directory on {day}"))
def read_dir_on(runner, corpus, monkeypatch, day: str):
    # A directory read alone names no attester.
    monkeypatch.setenv("PUB_CREATED", f"{day}T12:00:00Z")
    runner.act("pub", "read", corpus.target, f"--dir={corpus.root / 'objects'}", cwd=corpus.root)


@when(parsers.parse("I read the publet's claim in the reader checkout on {day}"))
def read_in_reader_on(runner, corpus, monkeypatch, day: str):
    monkeypatch.setenv("PUB_CREATED", f"{day}T12:00:00Z")
    runner.act("pub", "read", corpus.target, cwd=corpus.reader)


@when(parsers.parse("I ask the child's corpus status on {day}"))
def child_status_on(runner, corpus, monkeypatch, day: str):
    # The child checks its parent's records as it reads: $PUB_CREATED pins today.
    monkeypatch.setenv("PUB_CREATED", f"{day}T12:00:00Z")
    runner.act("pub", "corpus", "status", cwd=corpus.child)


@when("I import the reader checkout's objects")
def import_reader(runner, corpus):
    runner.act("pub", "corpus", "import", cwd=corpus.reader)


@when("I run pub corpus attest in the corpus")
def attest_legacy(runner, corpus):
    runner.act("pub", "corpus", "attest", cwd=corpus.root)


@when("I attest the corpus, the KMS signs the index's mu, and I attach it")
def attest_kms(runner, corpus):
    out = corpus.ok("corpus", "attest")
    assert "pending" in out, out
    index = next(line.split()[1] for line in out.splitlines() if line.startswith("attestation"))
    request = json.loads(corpus.ok("sign", "--prepare", "--purpose=attest", f"--target={index}"))
    (corpus.root / "request.json").write_text(json.dumps(request))
    signature = corpus.kms.sign_mu(bytes.fromhex(request["mu"]))
    runner.act("pub", "corpus", "attest", "--attach", "--request=request.json",
               f"--signature={signature.hex()}", cwd=corpus.root)


@when("the new key revises the old key's claim")
def revise_old_claim(corpus):
    doc = decode((corpus.root / "objects" / (corpus.target.replace(":", "_") + ".cbor")).read_bytes())
    corpus.claim = doc["body"]["sections"][0]["items"][0]["ref"]
    out = corpus.ok("revise", corpus.claim, "--content=tool.x 1.1 is the tool.")
    corpus.revision = out.split()[0]


# --- Then ------------------------------------------------------------------

def _status(corpus, where: Path) -> str:
    return json.loads(corpus.ok("read", "--json", corpus.target, cwd=where))["signature"]


@then(parsers.parse('reading it as JSON gives the signature "{status}"'))
def status_in_corpus(corpus, status: str):
    assert _status(corpus, corpus.root) == status


@then(parsers.parse('reading it as JSON in the reader checkout gives the signature "{status}"'))
def status_in_reader(corpus, status: str):
    assert _status(corpus, corpus.reader) == status


@then(parsers.parse('a reader checkout of the corpus that trusts the KMS key reads the claim as "{status}"'))
def kms_reader(corpus, status: str):
    _reader(corpus, corpus.new)
    assert _status(corpus, corpus.reader) == status


@then("the attestation's chunks cover every legacy object the corpus commits")
def chunks_cover(corpus):
    listed = {}
    for path in corpus.chunks():
        body = decode(path.read_bytes())["body"]
        listed.update({old: digest for old, digest in body["entries"]})
    for cid, data in corpus.objects().items():
        kind = kind_of(data)
        if kind.startswith("attestation"):
            continue
        legacy_sig = kind == "sig" and decode(data)["body"]["alg"] == "ed25519"
        if cid.startswith("pub:sha2-256:") or legacy_sig:
            old = cid_of(data)
            assert listed.get(old) == hashlib.sha384(data).digest(), cid


@then("the corpus's generation is as it was")
def same_generation(corpus):
    assert corpus.lock().get("generation") == corpus.generation


@then("the bundle of the old claim shows the revision as its lineage's head")
def revision_heads(corpus):
    corpus.ok("bundle", "--out=bundle")
    page = json.loads((corpus.root / "bundle" / "o" / f"{corpus.claim}.json").read_text())
    assert page["lineage"]["heads"] == [corpus.revision], page["lineage"]
