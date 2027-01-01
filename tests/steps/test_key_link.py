"""Steps for `pub key link`: a KMS key registered on its own, which signed a
corpus's later generation, is linked to the corpus's earlier key.

The corpus's later generation is signed as a release engine signs one: the
workspace names the KMS key's own key object in `author` and the KMS key
version in `key-ref`, and `$PUB_SIGNER` has the KMS sign. The KMS is a
stand-in: Python's cryptography holds an ML-DSA-87 key and signs the mu a
request carries, as Cloud KMS signs `digest.externalMu`.
"""

from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey
from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import cid_of, decode, kind_of, obj, text
from support.signing import CREATED, bstr

scenarios("../features/porcelain/key_link.feature")

KEY_REF = ("projects/p/locations/europe-north1/keyRings/release-keys/"
           "cryptoKeys/release-demo-schryer/cryptoKeyVersions/1")

# The program a release engine names in $PUB_SIGNER: it signs the mu of the
# request on its stdin with the stand-in KMS key.
SIGNER = """import json, sys
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey
key = MLDSA87PrivateKey.from_seed_bytes(bytes.fromhex(open(sys.argv[1]).read()))
print(key.sign_mu(bytes.fromhex(json.load(sys.stdin)["mu"])).hex())
"""


def _tool(slug: str, content: str) -> dict:
    return {
        "slug": slug, "tag": "TOOL-TOOLXX-10-2026", "title": f"Tool {slug}",
        "claims": {"identity": {
            "class": "archival", "scope": "the test",
            "content": content, "sources": ["https://example.org/x"]}},
        "sections": [{"heading": "Identity", "items": [{"ref": "#identity"}]}],
    }


class Corpus:
    def __init__(self, runner):
        self.runner = runner
        self.root = runner.cwd / "demo"
        self.child: Path | None = None

    def pub(self, *args: str, cwd: Path | None = None, env: dict[str, str] | None = None):
        return self.runner.run("pub", *args, cwd=cwd or self.root, env=env)

    def ok(self, *args: str, cwd: Path | None = None, env: dict[str, str] | None = None) -> str:
        proc = self.pub(*args, cwd=cwd, env=env)
        assert proc.returncode == 0, proc.stdout + proc.stderr
        return proc.stdout

    def config_path(self) -> Path:
        return self.root / ".publet" / "config"

    def config(self) -> dict[str, str]:
        lines = self.config_path().read_text().splitlines()
        return dict(line.split("=", 1) for line in lines if "=" in line)

    def publish(self, slug: str, content: str, env: dict[str, str] | None = None) -> None:
        path = self.root / "publets" / slug / "publet.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"created": "2026-09-12T00:00:00Z", **_tool(slug, content)},
                                   indent=2))
        self.ok("build", env=env)
        self.ok("publish", "--all", env=env)

    def kms_sign(self, target: str, purpose: str = "rotation") -> str:
        """Have the stand-in KMS sign `target` for `purpose`, through a
        prepared request, and return the request's file."""
        request = json.loads(self.ok("sign", "--prepare", f"--purpose={purpose}",
                                     f"--target={target}"))
        (self.root / "request.json").write_text(json.dumps(request))
        return self.kms.sign_mu(bytes.fromhex(request["mu"])).hex()


def _corpus(runner, name: str, legacy: bool) -> Corpus:
    c = Corpus(runner)
    c.root.mkdir()
    c.ok("corpus", "init", f"--name={name}")
    if legacy:
        made = runner.run("pub-sign", "--generate-key", "--legacy")
        assert made.returncode == 0, made.stderr
        secret = dict(line.split(" ", 1) for line in made.stdout.splitlines())["secret"]
        (c.root / ".publet" / "signing.key").write_text(secret.strip() + "\n")
        c.ok("sign", "--restore-key", "--principal=human", "--created=2026-01-01T00:00:00Z")
    else:
        c.ok("sign", "--generate-key", "--principal=human")
    c.old = c.config()["author"]
    c.ok("policy", f"--root={c.old}")
    c.publish("tool.x", "tool.x 1.0 is the tool.")
    return c


@given(parsers.parse('a corpus "{name}" whose legacy Ed25519 key published the publet "{slug}"'),
       target_fixture="corpus")
def legacy_corpus(runner, name: str, slug: str) -> Corpus:
    assert slug == "tool.x"
    return _corpus(runner, name, legacy=True)


@given(parsers.parse('a corpus "{name}" whose local ML-DSA-87 key published the publet "{slug}"'),
       target_fixture="corpus")
def mldsa_corpus(runner, name: str, slug: str) -> Corpus:
    assert slug == "tool.x"
    return _corpus(runner, name, legacy=False)


@given("a later generation of it signed through a KMS by a key object registered on its own")
def kms_release(corpus):
    """As a release engine signed: the KMS key's own key object, made without
    `rotates` as `pub key new --kms` makes one, authors the generation."""
    corpus.kms = MLDSA87PrivateKey.generate()
    public = corpus.kms.public_key().public_bytes_raw()
    (corpus.root / "kms.pub").write_bytes(public)
    key = obj("key", cid_of(public, "sha2-384"), CREATED, [
        ("alg", text("mldsa87")), ("pubkey", bstr(public)), ("principal", text("organization"))])
    corpus.key = cid_of(key, "sha2-384")
    (corpus.root / "objects" / (corpus.key.replace(":", "_") + ".cbor")).write_bytes(key)
    corpus.ok("corpus", "import")
    # The engine's workspace: the KMS key is `author`, and no local secret.
    saved = corpus.config_path().read_text()
    secret = corpus.root / ".publet" / "signing.key"
    aside = corpus.root / "signing.key.aside"
    secret.rename(aside)
    corpus.config_path().write_text(
        "".join(f"{line}\n" for line in saved.splitlines() if not line.startswith(("author=", "key-ref=")))
        + f"author={corpus.key}\nkey-ref={KEY_REF}\n")
    seed = corpus.root / "kms.seed"
    seed.write_text(corpus.kms.private_bytes_raw().hex())
    script = corpus.root / "kms-signer.py"
    script.write_text(SIGNER)
    program = corpus.root / "kms-signer"
    program.write_text(f"#!/bin/sh\nexec {sys.executable} {script} {seed}\n")
    program.chmod(0o755)
    corpus.publish("tool.x", "tool.x 1.1 is the tool.", env={"PUB_SIGNER": str(program)})
    # Back to the laptop's workspace: the corpus's own key.
    aside.rename(secret)
    corpus.config_path().write_text(saved)


def _link(corpus, *from_retired: str) -> None:
    out = corpus.ok("key", "link", f"--to={corpus.key}", f"--kms={KEY_REF}",
                    "--public-key=kms.pub", *from_retired)
    corpus.link = next(line.split()[1] for line in out.splitlines() if line.startswith("link "))
    signature = corpus.kms_sign(corpus.link)
    corpus.ok("sign", "--attach", "--request=request.json", f"--signature={signature}")
    out = corpus.ok("corpus", "attest")
    if "pending" in out:
        index = next(line.split()[1] for line in out.splitlines() if line.startswith("attestation"))
        signature = corpus.kms_sign(index, "attest")
        corpus.ok("corpus", "attest", "--attach", "--request=request.json",
                  f"--signature={signature}")


@given("the corpus links its key to the KMS key, the KMS signs the link, and the corpus attests")
def link_and_attest(corpus):
    _link(corpus)


@given("the corpus succeeds its key to the KMS key, which signs the rotation")
def succeed_to_kms(corpus):
    out = corpus.ok("key", "succeed", f"--kms={KEY_REF}", "--public-key=kms.pub",
                    "--principal=organization")
    successor = next(line.split()[1] for line in out.splitlines() if line.startswith("key "))
    signature = corpus.kms_sign(successor)
    corpus.ok("sign", "--attach", "--request=request.json", f"--signature={signature}")


@given("the corpus links its retired key to the KMS key, the KMS signs the link, and the corpus attests")
def link_retired_and_attest(corpus):
    _link(corpus, f"--from-retired={corpus.old}")


def _begin(corpus, *args: str) -> str:
    """`pub key link` with its KMS half never signed, as a KMS call that
    failed leaves it. It is made a day earlier, so the link made again is
    another object. Returns the link's identifier."""
    out = corpus.ok("key", "link", f"--to={corpus.key}", f"--kms={KEY_REF}",
                    "--public-key=kms.pub", *args,
                    env={"PUB_CREATED": "2026-12-30T00:00:00Z"})
    return next(line.split()[1] for line in out.splitlines() if line.startswith("link "))


@given("the corpus begins a link of its key to the KMS key, which the KMS never signs")
def begin_link(corpus):
    corpus.begun = _begin(corpus)


@given("the corpus begins a link of another key of its own to the KMS key, which the KMS never signs")
def begin_link_elsewhere(corpus):
    """The workspace holds another key for a while, as a mistaken restore
    leaves it; that key begins a link, and the corpus's own key is put back
    among the retired keys, where a succession would have left it."""
    publet = corpus.root / ".publet"
    own = (publet / "signing.key").read_text()
    made = corpus.runner.run("pub-sign", "--generate-key", "--legacy")
    assert made.returncode == 0, made.stderr
    secret = dict(line.split(" ", 1) for line in made.stdout.splitlines())["secret"]
    (publet / "signing.key").write_text(secret.strip() + "\n")
    config = corpus.config_path()
    config.write_text("".join(f"{line}\n" for line in config.read_text().splitlines()
                              if not line.startswith("author=")))
    corpus.ok("sign", "--restore-key", "--principal=human", "--created=2026-01-02T00:00:00Z")
    other = corpus.config()["author"]
    assert other != corpus.old
    corpus.begun = _begin(corpus)
    tail = corpus.old.rsplit(":", 1)[1]
    (publet / "retired" / f"signing.key.{tail}").write_text(own)


@given(parsers.parse("a copy of the corpus without {whose} signature of the link"))
def copy_without(corpus, whose: str):
    signer = {"the old key's": corpus.old, "the KMS key's": corpus.key}[whose]
    copy = corpus.runner.cwd / "copy"
    shutil.copytree(corpus.root, copy, ignore=shutil.ignore_patterns(".publet"))
    removed = 0
    for path in (copy / "objects").glob("*.cbor"):
        data = path.read_bytes()
        if kind_of(data) != "sig":
            continue
        sig = decode(data)
        if sig["body"].get("target") == corpus.link and sig["author"] == signer:
            path.unlink()
            removed += 1
    assert removed == 1, f"{removed} signatures of the link by {signer}"
    corpus.parent = copy


def _child(corpus, name: str, trust: str | None) -> None:
    parent = getattr(corpus, "parent", corpus.root)
    corpus.child = corpus.runner.cwd / name
    corpus.child.mkdir()
    corpus.ok("corpus", "init", f"--name={name}", f"--parent=base=../{parent.name}",
              cwd=corpus.child)
    if trust is not None:
        config = corpus.child / ".publet" / "config"
        config.write_text((config.read_text() if config.exists() else "") + f"attest-trust={trust}\n")


@given(parsers.parse('a child corpus "{name}" of the corpus'))
def child_of_corpus(corpus, name: str):
    _child(corpus, name, None)


@given(parsers.parse('a child corpus "{name}" of the copy'))
def child_of_copy(corpus, name: str):
    _child(corpus, name, None)


@given(parsers.parse('a child corpus "{name}" of the corpus that trusts the KMS key'))
def child_trusting(corpus, name: str):
    _child(corpus, name, corpus.key)


# --- When ------------------------------------------------------------------

@when("I ask the child's corpus status")
def child_status(runner, corpus):
    runner.act("pub", "corpus", "status", cwd=corpus.child)


@when(parsers.parse("I ask the child's corpus status on {day}"))
def child_status_on(runner, corpus, monkeypatch, day: str):
    monkeypatch.setenv("PUB_CREATED", f"{day}T12:00:00Z")
    runner.act("pub", "corpus", "status", cwd=corpus.child)


@when("I attest the corpus")
def attest(runner, corpus):
    runner.act("pub", "corpus", "attest", cwd=corpus.root)


@when("I link the corpus's key to the KMS key object with another public key")
def link_other(runner, corpus):
    other = MLDSA87PrivateKey.generate().public_key().public_bytes_raw()
    (corpus.root / "other.pub").write_bytes(other)
    runner.act("pub", "key", "link", f"--to={corpus.key}", f"--kms={KEY_REF}",
               "--public-key=other.pub", cwd=corpus.root)


# --- Then ------------------------------------------------------------------

@then("the corpus's author is still its legacy key")
def author_unchanged(corpus):
    config = corpus.config()
    assert config["author"] == corpus.old
    assert not config.get("key-ref")
    assert (corpus.root / ".publet" / "signing.key").exists()
