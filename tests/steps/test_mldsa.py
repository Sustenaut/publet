"""Steps for ML-DSA-87 signing, and the prepare/attach contract for a key
held elsewhere, through pub-sign."""

from __future__ import annotations

import hashlib
import json

from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PublicKey
from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import cid_of, minimal_object

scenarios("../features/plumbing/mldsa.feature")

DOMAIN = b"pub/v1/sig"


def signed_message(purpose: str, target: bytes) -> bytes:
    """Section 4.4's message, written here again rather than read from the build."""
    return DOMAIN + b"\x00" + purpose.encode() + b"\x00" + target


def external_mu(public_key: bytes, message: bytes) -> bytes:
    """FIPS 204 section 6.2, with the empty context: Python's SHAKE256, not the build's."""
    tr = hashlib.shake_256(public_key).digest(64)
    return hashlib.shake_256(tr + b"\x00\x00" + message).digest(64)


# --- Given -----------------------------------------------------------------

@given("a well-formed object", target_fixture="payload")
def well_formed_object() -> bytes:
    return minimal_object()


@given("an ML-DSA-87 key", target_fixture="key")
def mldsa_key(runner) -> dict:
    # No --alg: ML-DSA-87 is the default.
    ran = runner.run("pub-sign", "--generate-key")
    assert ran.code == 0, ran.stderr
    lines = dict(line.split(" ", 1) for line in ran.stdout.strip().splitlines())
    assert len(bytes.fromhex(lines["public"])) == 2592
    return {"secret": lines["secret"], "public": lines["public"]}


@given("a legacy Ed25519 key", target_fixture="key")
def ed25519_key(runner) -> dict:
    ran = runner.run("pub-sign", "--generate-key", "--legacy")
    assert ran.code == 0, ran.stderr
    lines = dict(line.split(" ", 1) for line in ran.stdout.strip().splitlines())
    assert len(bytes.fromhex(lines["public"])) == 32
    return {"secret": lines["secret"], "public": lines["public"]}


@given(parsers.parse('an ML-DSA-87 key held elsewhere as "{key_ref}"'), target_fixture="key")
def key_elsewhere(runner, key_ref: str) -> dict:
    key = mldsa_key(runner)
    key["ref"] = key_ref
    return key


def prepare(runner, scratch, key: dict, purpose: str, payload: bytes):
    ran = runner.run("pub-sign", f"--purpose={purpose}", "--prepare",
                     f"--key-ref={key['ref']}", f"--key={key['public']}", stdin=payload)
    assert ran.code == 0, ran.stderr
    (scratch / "request.json").write_text(ran.stdout)
    return ran


@given(parsers.parse('a request prepared for it with purpose "{purpose}"'), target_fixture="prepared")
def request_prepared(runner, scratch, key: dict, payload: bytes, purpose: str):
    return prepare(runner, scratch, key, purpose, payload)


# --- When ------------------------------------------------------------------

@when(parsers.parse('I sign it with that key for purpose "{signed}" and verify it for purpose "{checked}"'),
      target_fixture="result")
def sign_and_verify(runner, key: dict, payload: bytes, signed: str, checked: str):
    made = runner.run("pub-sign", "--alg=mldsa87", f"--purpose={signed}", "--sign",
                      f"--key={key['secret']}", stdin=payload)
    assert made.code == 0, made.stderr
    assert len(bytes.fromhex(made.stdout.strip())) == 4627
    key["signature"], key["purpose"] = made.stdout.strip(), signed
    return runner.run("pub-sign", "--alg=mldsa87", f"--purpose={checked}", "--verify",
                      f"--key={key['public']}", f"--sig={made.stdout.strip()}", stdin=payload)


@when(parsers.parse('I generate a key with "{flag}"'))
def generate_with(runner, flag: str):
    runner.act("pub-sign", "--generate-key", flag)


@when(parsers.parse('I sign it with that key with --legacy for purpose "{purpose}" and verify it as ed25519'),
      target_fixture="result")
def sign_legacy(runner, key: dict, payload: bytes, purpose: str):
    made = runner.run("pub-sign", "--legacy", f"--purpose={purpose}", "--sign",
                      f"--key={key['secret']}", stdin=payload)
    assert made.code == 0, made.stderr
    assert len(bytes.fromhex(made.stdout.strip())) == 64
    return runner.run("pub-sign", "--alg=ed25519", f"--purpose={purpose}", "--verify",
                      f"--key={key['public']}", f"--sig={made.stdout.strip()}", stdin=payload)


@when(parsers.parse('I sign it with that key with "{flag}" alone'))
def sign_with(runner, key: dict, payload: bytes, flag: str):
    runner.act("pub-sign", flag, "--purpose=endorse", "--sign", f"--key={key['secret']}", stdin=payload)


@when(parsers.parse('I prepare a request for it with purpose "{purpose}"'), target_fixture="prepared")
def prepare_request(runner, scratch, key: dict, payload: bytes, purpose: str):
    return prepare(runner, scratch, key, purpose, payload)


@when(parsers.parse("I attach the key's signature of {which} for purpose \"{purpose}\""),
      target_fixture="result")
def attach(runner, key: dict, payload: bytes, prepared, which: str, purpose: str):
    signed = payload if which == "the object" else minimal_object(created="2026-09-12T10:00:01Z")
    made = runner.run("pub-sign", "--alg=mldsa87", f"--purpose={purpose}", "--sign",
                      f"--key={key['secret']}", stdin=signed)
    assert made.code == 0, made.stderr
    return runner.run("pub-sign", "--attach", "--request=request.json",
                      f"--sig={made.stdout.strip()}", stdin=payload)


# --- Then ------------------------------------------------------------------

@then("the verification succeeds")
def verification_succeeds(result):
    assert result.code == 0, result.stderr
    assert result.stdout.startswith("ok ")


@then("Python's ML-DSA-87 verifies the signature over the signed message")
def python_verifies(key: dict, payload: bytes):
    MLDSA87PublicKey.from_public_bytes(bytes.fromhex(key["public"])).verify(
        bytes.fromhex(key["signature"]), signed_message(key["purpose"], payload))


@then("the verification fails")
def verification_fails(result):
    assert result.code == 1, (result.code, result.stdout, result.stderr)


@then(parsers.parse("the request has exactly the fields {fields}"))
def request_fields(prepared, fields: str):
    want = [f.strip() for f in fields.replace(" and ", ", ").split(",")]
    assert sorted(json.loads(prepared.stdout)) == sorted(want)


@then("its message_id is the sha2-384 CID this suite computed for the object")
def message_id_is_cid(prepared, payload: bytes):
    assert json.loads(prepared.stdout)["message_id"] == cid_of(payload, "sha2-384")


@then("its mu is the external mu this suite computed for the signed message")
def mu_is_external_mu(prepared, payload: bytes):
    request = json.loads(prepared.stdout)
    assert request["algorithm"] == "mldsa87"
    message = signed_message(request["purpose"], payload)
    assert request["mu"] == external_mu(bytes.fromhex(request["public_key"]), message).hex()


@then("the signature is attached")
def attached(result):
    assert result.code == 0, result.stderr
    assert len(bytes.fromhex(result.stdout.strip())) == 4627


@then("nothing is attached")
def not_attached(result):
    assert result.code == 1, (result.code, result.stdout, result.stderr)
    assert result.stdout == ""
