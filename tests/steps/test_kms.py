"""Steps for `pub key new --kms`, `pub sign --prepare/--attach` and
`pub key succeed`. The KMS here is a stand-in: Python's cryptography holds
an ML-DSA-87 key and signs the mu each request carries, as Cloud KMS signs
`digest.externalMu`. Signatures are checked with the same library, not with
publet's code."""

from __future__ import annotations

import hashlib
import json
import sys

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey, MLDSA87PublicKey
from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import cid_of

scenarios("../features/porcelain/kms_keys.feature")

KEY_REF = ("projects/p/locations/europe-north1/keyRings/release-keys/"
           "cryptoKeys/release-test-schryer/cryptoKeyVersions/1")
VERIFIERS = {"mldsa87": MLDSA87PublicKey, "ed25519": Ed25519PublicKey}


def _ok(out) -> str:
    assert out.code == 0, out.stderr
    return out.stdout


def _config(runner) -> dict[str, str]:
    lines = (runner.cwd / ".publet" / "config").read_text().splitlines()
    return dict(line.split("=", 1) for line in lines if "=" in line)


def _read(runner, cid: str) -> dict:
    return json.loads(_ok(runner.run("pub", "read", "--json", cid)))


def _signed_message(purpose: str, target: bytes) -> bytes:
    return b"pub/v1/sig\x00" + purpose.encode() + b"\x00" + target


def _mu(public_key: bytes, message: bytes) -> bytes:
    """FIPS 204's external mu, with the empty context."""
    tr = hashlib.shake_256(public_key).digest(64)
    return hashlib.shake_256(tr + b"\x00\x00" + message).digest(64)


# --- Given -----------------------------------------------------------------

@given("a workspace", target_fixture="ws")
def workspace(runner) -> dict:
    _ok(runner.run("pub", "init"))
    return {}


@given("an ML-DSA-87 key a KMS holds")
def kms_key(runner, ws):
    ws["kms"] = MLDSA87PrivateKey.generate()
    (runner.cwd / "kms.pub").write_bytes(ws["kms"].public_key().public_bytes_raw())


@given("a file of 32 bytes posing as a KMS key's public key")
def short_key(runner, ws):
    (runner.cwd / "kms.pub").write_bytes(bytes(32))


def _claim(runner, ws):
    ws["claim"] = _ok(runner.run("pub", "compose", "--class=normative", "--scope=unconditional",
                                 "--content=Trays rest on the lowest shelf.")).split()[0]


@given("a workspace whose author is a KMS key, and a claim it composed", target_fixture="ws")
def kms_workspace(runner) -> dict:
    ws = workspace(runner)
    kms_key(runner, ws)
    _ok(runner.run("pub", "key", "new", f"--kms={KEY_REF}", "--public-key=kms.pub",
                   "--principal=organization"))
    _claim(runner, ws)
    return ws


@given("a workspace with a local key, and a claim it composed", target_fixture="ws")
def local_workspace(runner) -> dict:
    ws = workspace(runner)
    _ok(runner.run("pub", "sign", "--generate-key", "--principal=human"))
    ws["old"] = _config(runner)["author"]
    _claim(runner, ws)
    return ws


@given("a workspace with a legacy Ed25519 key, and a claim it composed", target_fixture="ws")
def legacy_workspace(runner) -> dict:
    # A secret file of bare hex is an Ed25519 secret, as every workspace
    # made before ML-DSA-87 holds; --restore-key gives back its key object.
    ws = workspace(runner)
    made = dict(line.split(" ", 1)
                for line in _ok(runner.run("pub-sign", "--generate-key", "--legacy")).splitlines())
    (runner.cwd / ".publet" / "signing.key").write_text(made["secret"].strip() + "\n")
    _ok(runner.run("pub", "sign", "--restore-key", "--principal=human",
                   "--created=2026-01-01T00:00:00Z"))
    ws["old"] = _config(runner)["author"]
    _claim(runner, ws)
    return ws


# A stand-in for the program a release Job names in $PUB_SIGNER: it reads
# pubsign's request on stdin and prints the KMS's signature of its mu.
SIGNER = """import base64, hashlib, json, sys
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey
request = json.load(sys.stdin)
# The object signed comes with the request: its identifier is the request's.
target = base64.b64decode(request["target"], validate=True)
alg, _, digest = request["message_id"].removeprefix("pub:").partition(":")
made = {"sha2-384": hashlib.sha384, "sha2-256": hashlib.sha256}[alg](target).digest()
if base64.b32encode(made).decode().rstrip("=").lower() != digest:
    sys.exit("the request's target is not the object it names")
key = MLDSA87PrivateKey.from_seed_bytes(bytes.fromhex(open(sys.argv[1]).read()))
mu = bytes.fromhex(request["mu"])
if sys.argv[2] == "other":
    mu = bytes(reversed(mu))
elif sys.argv[2] == "fail":
    sys.exit(1)
print(key.sign_mu(mu).hex())
"""

TOOL = {
    "slug": "tool.demo",
    "tag": "TOOL-DEMOTL-10-2026",
    "title": "Demo tool",
    "claims": {"identity": {"class": "archival", "scope": "the demo-tool 1.0.0 release",
                            "content": "demo-tool 1.0.0 is distributed at https://example.org/demo-tool."}},
    "sections": [{"heading": "Identity", "items": [{"ref": "#identity"}]}],
}


@given("a workspace whose author is a KMS key, and a source tree", target_fixture="ws")
def kms_workspace_tree(runner) -> dict:
    ws = workspace(runner)
    kms_key(runner, ws)
    _ok(runner.run("pub", "key", "new", f"--kms={KEY_REF}", "--public-key=kms.pub",
                   "--principal=organization"))
    path = runner.cwd / "publets" / TOOL["slug"] / "publet.json"
    path.parent.mkdir(parents=True)
    path.write_text(json.dumps({"created": "2026-09-12T00:00:00Z", **TOOL}, indent=2))
    ws["before"] = _listed(runner)
    return ws


@given("a workspace whose author is a KMS key, a leftover local secret, and a source tree", target_fixture="ws")
def kms_workspace_leftover(runner) -> dict:
    ws = kms_workspace_tree(runner)
    # A local ML-DSA-87 secret that is not the KMS key, as a stale checkout
    # might keep: `author` still names the KMS key.
    other = MLDSA87PrivateKey.generate().private_bytes_raw().hex()
    (runner.cwd / ".publet" / "signing.key").write_text(f"mldsa87:{other}\n")
    return ws


@given(parsers.parse("PUB_SIGNER names a program that {does}"))
def signer(runner, ws, monkeypatch, does: str):
    mode = {"has the KMS sign each request's mu": "mu", "has the KMS sign other bytes": "other",
            "exits 1": "fail"}[does]
    (runner.cwd / "kms.seed").write_text(ws["kms"].private_bytes_raw().hex())
    program = runner.cwd / "kms-signer"
    program.write_text(f"#!/bin/sh\nexec {sys.executable} {runner.cwd / 'kms-signer.py'} "
                       f"{runner.cwd / 'kms.seed'} {mode}\n")
    program.chmod(0o755)
    (runner.cwd / "kms-signer.py").write_text(SIGNER)
    monkeypatch.setenv("PUB_SIGNER", str(program))


# --- When ------------------------------------------------------------------

@when(parsers.parse('I run pub key "{args}"'))
def run_pub(runner, ws, args: str):
    argv = args.replace("{claim}", ws.get("claim", "")).split()
    ws["result"] = runner.act("pub", *argv)


@when("I register the KMS key")
def register(runner, ws):
    runner.act("pub", "key", "new", f"--kms={KEY_REF}", "--public-key=kms.pub",
               "--principal=organization")


@when("I succeed the workspace's key with the KMS key")
def succeed_with_kms(runner, ws):
    runner.act("pub", "key", "succeed", f"--kms={KEY_REF}", "--public-key=kms.pub",
               "--principal=organization")


def _prepare_sign_attach(runner, ws, purpose: str, target: str, other: bool):
    request = _ok(runner.run("pub", "sign", "--prepare", f"--purpose={purpose}",
                             f"--target={target}"))
    (runner.cwd / "request.json").write_text(request)
    mu = bytes.fromhex(json.loads(request)["mu"])
    if other:
        public = ws["kms"].public_key().public_bytes_raw()
        mu = _mu(public, _signed_message(purpose, b"other bytes"))
    signature = ws["kms"].sign_mu(mu)
    runner.act("pub", "sign", "--attach", "--request=request.json",
               f"--signature={signature.hex()}")


@when(parsers.parse('I prepare the claim\'s "{purpose}" signature, the KMS signs its mu, and I attach it'))
def attach_claim(runner, ws, purpose: str):
    _prepare_sign_attach(runner, ws, purpose, ws["claim"], other=False)


@when(parsers.parse('I prepare the claim\'s "{purpose}" signature, the KMS signs other bytes, '
                    'and I attach it'))
def attach_other(runner, ws, purpose: str):
    _prepare_sign_attach(runner, ws, purpose, ws["claim"], other=True)


@when(parsers.parse('I prepare the new key\'s "{purpose}" signature, the KMS signs its mu, '
                    'and I attach it'))
def attach_rotation(runner, ws, purpose: str):
    _prepare_sign_attach(runner, ws, purpose, _config(runner)["author"], other=False)


# --- Then ------------------------------------------------------------------

@then(parsers.parse('the workspace\'s author is an "{alg}" key named by "{hash_alg}"'))
def author_alg(runner, alg: str, hash_alg: str):
    author = _config(runner)["author"]
    assert author.startswith(f"pub:{hash_alg}:"), author
    key = _read(runner, author)["object"]
    assert key["type"] == "key" and key["body"]["alg"] == alg, key


@then("the workspace's author is the KMS key")
def author_is_kms(runner, ws):
    key = _read(runner, _config(runner)["author"])["object"]
    assert key["body"]["alg"] == "mldsa87"
    assert bytes.fromhex(key["body"]["pubkey"]["$bytes"]) == ws["kms"].public_key().public_bytes_raw()


@then("the workspace holds no secret")
def no_secret(runner):
    assert not (runner.cwd / ".publet" / "signing.key").exists()


@then("the workspace's key-ref is the KMS key version")
def key_ref(runner):
    assert _config(runner)["key-ref"] == KEY_REF


@then(parsers.parse('reading the claim as JSON gives the signature "{status}"'))
def claim_signature(runner, ws, status: str):
    assert _read(runner, ws["claim"])["signature"] == status


@then("the request names the claim, the purpose and the KMS key, with a mu this suite computed")
def request_fields(runner, ws):
    request = json.loads(ws["result"].stdout)
    assert list(request) == ["version", "message_id", "purpose", "key_ref", "algorithm",
                             "public_key", "mu"]
    assert request["message_id"] == ws["claim"]
    assert request["purpose"] == "authored" and request["key_ref"] == KEY_REF
    public = bytes.fromhex(request["public_key"])
    assert public == ws["kms"].public_key().public_bytes_raw()
    claim = _held_bytes(runner, ws["claim"])
    assert request["mu"] == _mu(public, _signed_message("authored", claim)).hex()


def _listed(runner) -> set[str]:
    return set(_ok(runner.run("pub-store", "--store=.publet/objects.redb", "list")).split())


def _kms_signed(runner, ws) -> dict[str, dict]:
    """Each `sig` object by the KMS key, by its target, checked here."""
    author = _config(runner)["author"]
    public = ws["kms"].public_key()
    out = {}
    for cid in _listed(runner):
        obj = _read(runner, cid)["object"]
        body = obj["body"]
        if obj["type"] != "sig" or obj["author"] != author:
            continue
        public.verify(bytes.fromhex(body["value"]["$bytes"]),
                      _signed_message(body["purpose"], _held_bytes(runner, body["target"])))
        out[body["target"]] = body
    return out


@then(parsers.parse('every object the build made carries an "{purpose}" signature by the KMS key, '
                    'checked here'))
def build_signed_by_kms(runner, ws, purpose: str):
    signed = _kms_signed(runner, ws)
    made = {cid for cid in _listed(runner) - ws["before"]
            if _read(runner, cid)["object"]["type"] != "sig"}
    assert made and made <= set(signed), (made - set(signed))
    assert {body["purpose"] for body in signed.values()} == {purpose}
    assert {body["alg"] for body in signed.values()} == {"mldsa87"}


@then("no object carries a signature by the KMS key")
def none_signed_by_kms(runner, ws):
    assert _kms_signed(runner, ws) == {}


def _held_bytes(runner, cid: str) -> bytes:
    out = runner.run("pub-cat", "--store=.publet/objects.redb", cid)
    assert out.code == 0, out.stderr
    data = out.out
    assert cid_of(data, cid.split(":")[1]) == cid
    return data


def _rotation_signers(runner, new: str) -> set[str]:
    """The keys whose `rotation` signature over the new key's object
    verifies, checked here with Python's cryptography."""
    listed = _ok(runner.run("pub-store", "--store=.publet/objects.redb", "list")).split()
    target = _held_bytes(runner, new)
    signers = set()
    for cid in listed:
        obj = _read(runner, cid)["object"]
        body = obj["body"]
        if obj["type"] != "sig" or body.get("target") != new or body.get("purpose") != "rotation":
            continue
        key = _read(runner, obj["author"])["object"]["body"]
        assert body["alg"] == key["alg"]
        VERIFIERS[key["alg"]].from_public_bytes(bytes.fromhex(key["pubkey"]["$bytes"])).verify(
            bytes.fromhex(body["value"]["$bytes"]), _signed_message("rotation", target))
        signers.add(obj["author"])
    return signers


@then(parsers.parse('the new key rotates the old one, signed by both for "{purpose}"'))
def rotated_by_both(runner, ws, purpose: str):
    new = _config(runner)["author"]
    assert _read(runner, new)["object"]["body"]["rotates"] == ws["old"]
    assert _rotation_signers(runner, new) == {ws["old"], new}


@then("the new key rotates the old one, signed by the old key alone")
def rotated_by_old(runner, ws):
    new = _config(runner)["author"]
    assert _read(runner, new)["object"]["body"]["rotates"] == ws["old"]
    assert _rotation_signers(runner, new) == {ws["old"]}
