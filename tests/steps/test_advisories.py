"""Steps for the advisories this repository ignores: deny.toml's ignores
end on the day their reason names, OSV's ignore the same advisories until
the same day, and the cargo configuration keeps the backend an ignored
advisory is about out of every build here."""

from __future__ import annotations

import re
import tomllib
from datetime import UTC, date, datetime
from pathlib import Path

from pytest_bdd import parsers, scenarios, then, when

scenarios("../features/advisories.feature")

ROOT = Path(__file__).resolve().parents[2]


@when("I read the advisories deny.toml ignores", target_fixture="ignored")
def ignored():
    entries = tomllib.loads((ROOT / "deny.toml").read_text())["advisories"]["ignore"]
    out = {}
    for entry in entries:
        assert isinstance(entry, dict), f"{entry} has no reason"
        until = re.match(r"until (\d{4}-\d{2}-\d{2}): .+", entry.get("reason", ""))
        assert until, f"{entry['id']}'s reason does not say until when"
        out[entry["id"]] = date.fromisoformat(until[1])
    return out


@then("each says until when, and that day has not come")
def not_come(ignored):
    today = datetime.now(UTC).date()
    assert not [f"{name} was ignored until {day}" for name, day in ignored.items() if day <= today]


@then(parsers.parse('the OSV ignores beside "{lock}" are the same, until the same days'))
def same_osv(ignored, lock: str):
    osv = tomllib.loads((ROOT / lock).with_name("osv-scanner.toml").read_text())["IgnoredVulns"]
    assert {v["id"]: v["ignoreUntil"].date() for v in osv} == ignored
    assert all(v["reason"] for v in osv)


@when("I read the cargo configuration", target_fixture="cargo_config")
def cargo_config():
    return tomllib.loads((ROOT / ".cargo" / "config.toml").read_text())


@then("builds for x86_64 use curve25519-dalek's simd backend")
def simd(cargo_config):
    [(target, given)] = cargo_config["target"].items()
    assert 'target_arch = "x86_64"' in target
    assert given["rustflags"] == ["--cfg", 'curve25519_dalek_backend="simd"']
