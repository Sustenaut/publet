"""Steps for the date pub gives the keys, signatures and objects it makes."""

from __future__ import annotations

import json
from datetime import UTC, datetime

from pytest_bdd import given, parsers, scenarios, then, when

scenarios("../features/porcelain/created.feature")


def _ok(out) -> str:
    assert out.code == 0, out.stderr
    return out.stdout


def _created(runner, cid: str) -> str:
    return json.loads(_ok(runner.run("pub", "read", cid, "--json")))["object"]["created"]


def _recent(created: str) -> None:
    then_ = datetime.strptime(created, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=UTC)
    assert abs((datetime.now(UTC) - then_).total_seconds()) < 60, created


@given("a workspace to sign in", target_fixture="ws")
def workspace(runner):
    _ok(runner.run("pub", "init"))
    return {}


@given("pub's dates are not pinned")
def unpinned(monkeypatch):
    monkeypatch.delenv("PUB_CREATED", raising=False)


@given(parsers.parse('pub\'s dates are pinned to "{instant}"'))
def pinned(monkeypatch, instant):
    monkeypatch.setenv("PUB_CREATED", instant)


@given("a key and an object to sign")
def key_and_object(runner, ws):
    ws["author"] = _ok(runner.run("pub", "sign", "--generate-key", "--principal=human")).split()[1]
    ws["target"] = _ok(runner.run("pub", "compose", "--class=definitional", "--scope=unconditional",
                                  "--content=A term means this.")).split()[0]


@when("I make a key", target_fixture="result")
def make_key(runner, ws):
    result = runner.act("pub", "sign", "--generate-key", "--principal=human")
    ws["key"] = result.stdout.split()[1] if result.code == 0 else None
    return result


@when(parsers.parse('I make a key with "{flag}"'), target_fixture="result")
def make_key_with(runner, ws, flag):
    result = runner.act("pub", "sign", "--generate-key", "--principal=human", flag)
    ws["key"] = result.stdout.split()[1] if result.code == 0 else None
    return result


@when("I sign the object", target_fixture="result")
def sign_object(runner, ws):
    result = runner.act("pub", "sign", "--purpose=authored", f"--target={ws['target']}")
    ws["sig"] = result.stdout.split()[0] if result.code == 0 else None
    return result


@then("the key is dated within a minute of now")
def key_now(runner, ws):
    _recent(_created(runner, ws["key"]))


@then(parsers.parse('the key is dated "{instant}"'))
def key_dated(runner, ws, instant):
    assert _created(runner, ws["key"]) == instant


@then("the signature is dated within a minute of now")
def sig_now(runner, ws):
    _recent(_created(runner, ws["sig"]))



def _flags(ws, command: str) -> list[str]:
    """The fewest arguments `pub COMMAND` authors an object with."""
    target = ws["target"]
    return {
        "compose": ["--class=definitional", "--scope=unconditional", "--content=Another term means that."],
        "annotate": ["--kind=classifies", f"--target={target}", f"--subject={target}",
                     "--scope=unconditional"],
        "relate": ["--kind=supports", f"--from={ws.get('other')}", f"--to={target}", "--scope=unconditional"],
        "revise": [target, "--content=A term means that."],
        "document": ["--title=A document", "--section=One", f"--item={target}"],
        "policy": [f"--root={ws['author']}"],
    }[command]


@when(parsers.parse("I author an object with pub {command}"), target_fixture="result")
def author_with(runner, ws, command):
    if command == "domain":
        # A domain is made from a directory of objects, and written into it.
        where = runner.cwd / "domain"
        where.mkdir()
        claim = runner.run("pub-cat", "--store=.publet/objects.redb", ws["target"])
        assert claim.code == 0, claim.stderr
        (where / (ws["target"].replace(":", "_") + ".cbor")).write_bytes(claim.out)
        result = runner.act("pub", "domain", f"--dir={where}", "--label=test", "--bound=1000000")
        ws["read"] = [f"--dir={where}"]
        ws["authored"] = next((w for line in result.stdout.splitlines() if line.startswith("domain")
                               for w in line.split() if w.startswith("pub:")), None)
        return result
    if command == "relate":
        ws["other"] = _ok(runner.run("pub", "compose", "--class=definitional", "--scope=unconditional",
                                     "--content=Grounds for it.")).split()[0]
    result = runner.act("pub", command, *_flags(ws, command))
    ws["read"] = []
    ws["authored"] = result.stdout.split()[0] if result.code == 0 else None
    return result


def _authored_created(runner, ws) -> str:
    out = _ok(runner.run("pub", "read", *ws["read"], "--json", ws["authored"]))
    return json.loads(out)["object"]["created"]


@then("the authored object is dated within a minute of now")
def authored_now(runner, ws):
    _recent(_authored_created(runner, ws))


@then(parsers.parse('the authored object is dated "{instant}"'))
def authored_dated(runner, ws, instant):
    assert _authored_created(runner, ws) == instant
