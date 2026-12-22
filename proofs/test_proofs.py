"""Steps for the proofs' features: what Lean says of the theorems, and whether
publet-core answers as the specification does.

`make proofs` builds both programs first. Answers.lean says what a question
looks like.
"""

from __future__ import annotations

import random
import re
import subprocess
from pathlib import Path

import pytest
from pytest_bdd import parsers, scenarios, then, when

HERE = Path(__file__).parent
SPECIFICATION = HERE / ".lake" / "build" / "bin" / "answers"
PUBLET_CORE = HERE / "answers" / "target" / "release" / "publet-core-answers"
# Lean's own: a proof that uses no more is checked by Lean's kernel throughout.
STANDARD = {"propext", "Classical.choice", "Quot.sound"}
# The first argument that needs each width, and the largest there is.
EDGES = [0, 24, 2**8, 2**16, 2**32, 2**64]
SEED = 20261222

scenarios("proofs.feature")
scenarios("publet-core.feature")


@pytest.fixture
def seen() -> dict:
    """What the scenario asked, and what it was told."""
    return {}


def _near(limit: int) -> list[int]:
    """Each edge and its neighbours, below `limit`."""
    return sorted({n for edge in EDGES for n in (edge - 1, edge, edge + 1) if 0 <= n < limit})


def _ask(seen: dict, questions: list[str]) -> None:
    questions = list(dict.fromkeys(questions))
    asked = "".join(f"{question}\n" for question in questions)
    seen["questions"] = questions
    for name, program in (("specification", SPECIFICATION), ("publet-core", PUBLET_CORE)):
        done = subprocess.run([str(program)], input=asked, capture_output=True, text=True,
                              timeout=300, check=False)
        assert done.returncode == 0, f"{name} failed:\n{done.stderr}"
        seen[name] = done.stdout.splitlines()
        assert len(seen[name]) == len(questions), f"{name} left questions unanswered"


# --- the proofs ----------------------------------------------------------------


@when(parsers.parse('Lean is asked what "{theorem}" rests on'))
def _axioms(seen: dict, theorem: str) -> None:
    done = subprocess.run(["lake", "env", "lean", "Axioms.lean"], cwd=HERE,
                          capture_output=True, text=True, timeout=300, check=False)
    assert done.returncode == 0, done.stdout + done.stderr
    says = re.search(rf"'{re.escape(theorem)}' (?:depends on axioms: \[([^\]]*)\]|does not depend on any axioms)",
                     done.stdout)
    assert says, f"Axioms.lean does not ask about {theorem}:\n{done.stdout}"
    seen["axioms"] = set(re.split(r",\s*", says[1])) if says[1] else set()


@then("it rests on nothing but propext, Classical.choice and Quot.sound")
def _standard(seen: dict) -> None:
    assert seen["axioms"] <= STANDARD, f"it also rests on {', '.join(seen['axioms'] - STANDARD)}"


# --- publet-core ---------------------------------------------------------------


@when("both are asked to decode every integer of one or two bytes, every sixteen-bit one, "
      "and samples and near misses of the longer ones")
def _decode(seen: dict) -> None:
    pick = random.Random(SEED)
    asked = []
    for major in (0, 1):
        first = [major << 5 | info for info in range(32)]
        asked += [bytes([b]) for b in first]
        asked += [bytes([b, n]) for b in first for n in range(256)]
        asked += [bytes([first[25]]) + n.to_bytes(2) for n in range(2**16)]
        for info, width in ((24, 1), (25, 2), (26, 4), (27, 8)):
            head = bytes([first[info]])
            arguments = _near(256**width)
            arguments += [pick.randrange(256**pick.randint(1, width)) for _ in range(10_000)]
            for n in arguments:
                whole = head + n.to_bytes(width)
                # As it should be, cut short, and with a byte left over.
                asked += [whole, whole[:-1], whole + b"\0"]
    _ask(seen, [f"decode {one.hex()}" for one in asked])


@when("both are asked for the head of every major type at each width and either side of it")
def _heads(seen: dict) -> None:
    # An integer's argument is any; a string's or a collection's is its
    # length, and one of 2^32 is more than there is memory to build.
    asked = [f"head {major} {n}" for major in (0, 1) for n in _near(2**64)]
    asked += [f"head {major} {n}" for major in (2, 3, 4, 5) for n in _near(2**17)]
    _ask(seen, asked)


@when("both are asked for the signed message of purposes and targets, with and without zero bytes")
def _messages(seen: dict) -> None:
    pick = random.Random(SEED)
    purposes = ["", "authored", "release", "rotation", "a\0b", "\0", "authored\0", "käyttö"]
    purposes += ["".join(pick.choices("\0abé", k=pick.randint(1, 6))) for _ in range(500)]
    targets = [b"", b"\0", b"\0\0", b"release\0", *(pick.randbytes(pick.randint(1, 40)) for _ in range(20))]
    _ask(seen, [f"message {p.encode().hex()} {t.hex()}" for p in purposes for t in targets])


@then("they give the same answers")
def _same(seen: dict) -> None:
    differ = [f"{q}: the specification says {s}, publet-core {c}"
              for q, s, c in zip(seen["questions"], seen["specification"], seen["publet-core"], strict=True) if s != c]
    assert "what?" not in seen["specification"], "a question the specification does not know"
    assert not differ, f"{len(differ)} of {len(seen['questions'])} differ:\n" + "\n".join(differ[:20])


@then("some were accepted and some refused")
def _both(seen: dict) -> None:
    refused = seen["specification"].count("no")
    assert 0 < refused < len(seen["questions"])
