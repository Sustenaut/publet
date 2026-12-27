"""Steps for corpora: `pub corpus`, `pub build` in a corpus, `pub delegate`.

Two corpora are made per scenario in sibling directories, each with its own
workspace and key, as a parent corpus and a project corpus would have.
"""

from __future__ import annotations

import json
import shutil
from pathlib import Path

from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import kind_of

scenarios("../features/porcelain/corpus.feature")


class Corpora:
    def __init__(self, runner):
        self.runner = runner
        self.parent = runner.cwd / "base"
        self.child = runner.cwd / "proj"

    def pub(self, where: Path, *args: str):
        return self.runner.run("pub", *args, cwd=where)

    def ok(self, where: Path, *args: str):
        proc = self.pub(where, *args)
        assert proc.returncode == 0, proc.stdout + proc.stderr
        return proc

    def publish(self, where: Path, *names: str):
        built = self.pub(where, "build")
        if built.returncode != 0:
            return built
        return self.pub(where, "publish", *(names or ("--all",)))

    def published(self, where: Path, *names: str):
        proc = self.publish(where, *names)
        assert proc.returncode == 0, proc.stdout + proc.stderr
        return proc

    def keyed(self, where: Path, label: str):
        out = self.ok(where, "sign", "--generate-key", "--principal=human", f"--label={label}")
        key = out.stdout.split()[1]
        self.ok(where, "policy", f"--root={key}")
        return key

    def source(self, where: Path, slug: str, body: dict):
        path = where / "publets" / slug / "publet.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"slug": slug, "created": "2026-09-12T00:00:00Z", **body}, indent=2))

    def lock(self, where: Path) -> dict:
        return json.loads((where / "corpus.lock").read_text())

    def cid(self, where: Path, slug: str) -> str:
        return next(r["cid"] for r in self.lock(where)["publets"] if r["slug"] == slug)


def tool(version: str, slug: str = "tool.x", tag: str = "TOOL-TOOLXX-10-2026") -> dict:
    return {
        "tag": tag, "title": f"Tool {slug}",
        "claims": {"identity": {
            "class": "archival", "scope": "the test",
            "content": f"{slug} {version} is the tool.",
            "data": {"columns": [{"name": "name"}, {"name": "version"}],
                     "rows": [[slug, version]]},
            "sources": ["https://example.org/x"]}},
        "sections": [{"heading": "Identity", "items": [{"ref": "#identity"}]}],
    }


def doc(*refs: str) -> dict:
    return {"tag": "PUB-DOCDOC-10-2026", "title": "A project doc",
            "sections": [{"heading": "Uses", "items": [
                {"ref": r, "role": "background"} for r in refs]}]}


# --- givens ------------------------------------------------------------------


@given(parsers.parse('a parent corpus "{name}" declaring the publet "{slug}" at version "{version}"'),
       target_fixture="corpora")
def parent_corpus(runner, name: str, slug: str, version: str):
    c = Corpora(runner)
    c.parent.mkdir()
    c.ok(c.parent, "corpus", "init", f"--name={name}")
    c.parent_key = c.keyed(c.parent, "Parent key")
    c.source(c.parent, slug, tool(version, slug))
    c.published(c.parent)
    return c


@given(parsers.parse('a child corpus "{name}" whose publet cites "{ref}"'))
def child_corpus(corpora, name: str, ref: str):
    c = corpora
    c.child.mkdir()
    c.ok(c.child, "corpus", "init", f"--name={name}", "--parent=base=../base")
    c.child_key = c.keyed(c.child, "Child key")
    c.refs = [ref]
    c.source(c.child, "doc", doc(*c.refs))


# --- whens -------------------------------------------------------------------


@when("I publish the child", target_fixture="result")
@when("I publish the child again", target_fixture="result")
def publish_child(corpora):
    return corpora.publish(corpora.child)


@when(parsers.parse('the child\'s publet cites "{ref}" and I build the child'),
      target_fixture="result")
def cite_bare(corpora, ref: str):
    corpora.source(corpora.child, "doc", doc(ref))
    return corpora.pub(corpora.child, "build")


@when(parsers.parse('the parent\'s "{slug}" becomes version "{version}" and the parent is rebuilt'))
def parent_advances(corpora, slug: str, version: str):
    corpora.source(corpora.parent, slug, tool(version, slug))
    corpora.published(corpora.parent)


@when("I ask the child's corpus status", target_fixture="result")
def status(corpora):
    return corpora.ok(corpora.child, "corpus", "status")


@when("I upgrade the child and publish it again", target_fixture="result")
def upgrade_publish(corpora):
    corpora.ok(corpora.child, "corpus", "upgrade")
    return corpora.publish(corpora.child)


@when(parsers.parse('the parent declares a new publet "{slug}" and is rebuilt'))
def parent_adds(corpora, slug: str):
    corpora.source(corpora.parent, slug, tool("1.0", slug, "TOOL-TOOLYY-10-2026"))
    corpora.published(corpora.parent)


@when(parsers.parse('the child\'s publet also cites "{ref}" and I build the child'),
      target_fixture="result")
def cite_newer(corpora, ref: str):
    corpora.source(corpora.child, "doc", doc(*corpora.refs, ref))
    return corpora.pub(corpora.child, "build")


@when("the child supersedes the parent's \"tool.x\" and I dry-run the child",
      target_fixture="result")
def supersede(corpora):
    corpora.source(corpora.child, "takeover", {
        "tag": "TOOL-TOOLXX-10-2026", "title": "Tool X, project edition",
        "supersedes": corpora.cid(corpora.parent, "tool.x"),
        "sections": [{"heading": "Identity",
                      "items": [{"ref": "base:tool.x#identity"}]}]})
    return corpora.ok(corpora.child, "build", "--dry-run")


@when("the parent delegates its lineage to the child's key and is rebuilt")
def delegate(corpora):
    corpora.ok(corpora.parent, "delegate", f"--to={corpora.child_key}")
    corpora.published(corpora.parent)


@when("I upgrade the child and dry-run it", target_fixture="result")
def upgrade_dry(corpora):
    corpora.ok(corpora.child, "corpus", "upgrade")
    return corpora.ok(corpora.child, "build", "--dry-run")


@when("I map the child's corpus as JSON", target_fixture="result")
def map_json(corpora):
    return corpora.ok(corpora.child, "corpus", "map", "--format=json")


@when(parsers.parse('the parent\'s key is rotated to one labelled "{label}"'))
def rotated(corpora, label: str):
    out = corpora.ok(corpora.parent, "sign", "--rotate", "--principal=human", f"--label={label}")
    lines = dict(line.split(None, 1) for line in out.stdout.splitlines() if line.strip()
                 and line.split()[0] in ("key", "rotates", "signed", "retired"))
    corpora.new_key = lines["key"].strip()
    corpora.rotation_sigs = [l.split()[1] for l in out.stdout.splitlines() if l.startswith("signed")]
    corpora.retired = lines["retired"].strip()


@when(parsers.parse('the parent\'s "{slug}" becomes version "{version}" and I dry-run the parent'),
      target_fixture="result")
def parent_dry(corpora, slug: str, version: str):
    corpora.source(corpora.parent, slug, tool(version, slug))
    return corpora.ok(corpora.parent, "build", "--dry-run")


@when("I publish the parent", target_fixture="result")
def publish_parent(corpora):
    return corpora.published(corpora.parent)


@when("the parent's secret key is replaced by another key's")
def wrong_secret(corpora):
    (corpora.parent / ".publet" / "signing.key").write_text("11" * 32 + "\n")


@when("I rotate the parent's key", target_fixture="result")
def rotate_parent(corpora):
    return corpora.pub(corpora.parent, "sign", "--rotate", "--principal=human")


# --- thens -------------------------------------------------------------------


@then(parsers.parse('the child\'s objects include the parent\'s "{slug}" claim'))
def copied(corpora, slug: str):
    name = corpora.cid(corpora.parent, slug).replace(":", "_") + ".cbor"
    assert (corpora.child / "objects" / name).exists()


@then("the child reads its publet with the parent directory moved away")
def reads_alone(corpora):
    corpora.parent.rename(corpora.parent.with_name("away"))
    try:
        out = corpora.pub(corpora.child, "read", corpora.cid(corpora.child, "doc"))
        assert out.returncode == 0, out.stderr
        assert "[local]" in out.stdout
    finally:
        corpora.parent.with_name("away").rename(corpora.parent)


@then(parsers.parse('the superseding publet is reported "{status}"'))
def takeover_status(result, status: str):
    assert any(line.startswith(status) and line.split()[1] == "takeover"
               for line in result.stdout.splitlines()), result.stdout


@then(parsers.parse("the child's generation is {index:d}"))
def generation(corpora, index: int):
    assert corpora.lock(corpora.child)["corpus"]["generation"]["index"] == index


@then(parsers.parse('the map holds corpora "{a}" and "{b}"'))
def map_corpora(result, a: str, b: str):
    assert json.loads(result.stdout)["corpora"] == [a, b]


@then(parsers.parse('the map shows "{a}" citing "{b}"'))
def map_cites(result, a: str, b: str):
    cites = json.loads(result.stdout)["cites"]
    assert any(c["from"]["corpus"] == a and c["to"]["corpus"] == b for c in cites), cites


@then(parsers.parse('the map shows an external link to "{url}"'))
def map_external(result, url: str):
    assert url in [e["url"] for e in json.loads(result.stdout)["external"]]


@when("I check the child's publet for rendering", target_fixture="result")
def render_check(corpora):
    return corpora.pub(corpora.child, "render", "doc", "--check")


@then(parsers.parse('the publet "{slug}" is reported "{status}"'))
def publet_status(result, slug: str, status: str):
    assert any(line.split()[:2] == [status, slug] for line in result.stdout.splitlines()), \
        result.stdout


@then("the parent's objects include its new key and the two rotation signatures")
def rotation_exported(corpora):
    for cid in [corpora.new_key, *corpora.rotation_sigs]:
        assert (corpora.parent / "objects" / (cid.replace(":", "_") + ".cbor")).exists(), cid
    assert len(corpora.rotation_sigs) == 2


@then("the parent's old secret is kept under .publet/retired")
def retired_kept(corpora):
    kept = Path(corpora.retired)
    assert kept.parent == corpora.parent / ".publet" / "retired", kept
    assert kept.exists() and (corpora.parent / ".publet" / "signing.key").exists()
    assert kept.read_text() != (corpora.parent / ".publet" / "signing.key").read_text()


def unsign(objects: Path, records: list[str]) -> None:
    """Remove the one signature that each of `records` has."""
    signatures = [
        path for path in objects.glob("*.cbor")
        if b"\x64type\x63sig" in (data := path.read_bytes())
        and any(record.encode() in data for record in records)
    ]
    assert len(signatures) == len(records), signatures
    for path in signatures:
        path.unlink()


@when("the signature of the parent's newest generation record is removed")
def unsign_parent_head(corpora):
    head = corpora.lock(corpora.parent)["corpus"]["generation"]["cid"]
    unsign(corpora.parent / "objects", [head])


@when("the signatures of all the parent's generation records are removed")
def unsign_parent(corpora):
    objects = corpora.parent / "objects"
    records = [path.stem.replace("_", ":") for path in objects.glob("*.cbor")
               if b"\x64type\x6ageneration" in path.read_bytes()]
    assert len(records) == 2, records
    unsign(objects, records)


@when("the parent signs its newest generation record again")
def sign_parent_head(corpora):
    """As a publisher repairs a corpus from before it signed."""
    head = corpora.lock(corpora.parent)["corpus"]["generation"]["cid"]
    corpora.ok(corpora.parent, "corpus", "import")
    signature = corpora.ok(corpora.parent, "sign", "--purpose=authored", f"--target={head}")
    corpora.ok(corpora.parent, "publish", f"--with={signature.stdout.strip()}")
    assert corpora.lock(corpora.parent)["corpus"]["generation"]["cid"] == head


@when("I upgrade the child", target_fixture="result")
def upgrade_child(corpora):
    return corpora.pub(corpora.child, "corpus", "upgrade")


@then(parsers.parse('the child is refused, naming "{fragment}"'))
def child_refused(result, fragment: str):
    assert result.returncode != 0, result.stdout
    assert fragment in result.stderr, result.stderr


@then("the child is not refused, and no unsigned generation is mentioned")
def child_accepted(result):
    assert result.returncode == 0, result.stderr
    assert "unsigned" not in result.stderr, result.stderr



# --- a fresh checkout: the store rebuilt from objects/ -------------------------


@when("I check the child out afresh, with only its key and author")
def fresh_checkout(corpora):
    """What a clone gives a release job: every committed file, and of the
    workspace only the secret key and the `author` line it is configured with."""
    fresh = corpora.runner.cwd / "fresh"
    shutil.copytree(corpora.child, fresh, ignore=shutil.ignore_patterns(".publet"))
    (fresh / ".publet").mkdir()
    shutil.copy2(corpora.child / ".publet" / "signing.key", fresh / ".publet" / "signing.key")
    config = (corpora.child / ".publet" / "config").read_text().splitlines()
    (fresh / ".publet" / "config").write_text(
        "".join(line + "\n" for line in config if line.startswith("author=")))
    corpora.fresh = fresh


@when("the child's publet is retitled and I publish both checkouts")
def retitle_both(corpora):
    body = {**doc(*corpora.refs), "title": "A project doc, revised"}
    for where in (corpora.child, corpora.fresh):
        corpora.source(where, "doc", body)
        corpora.published(where)


@then("both checkouts hold the same objects and the same lock, but for their own signatures")
def same_objects(corpora):
    # ML-DSA-87 signing is hedged (FIPS 204): each signature mixes in fresh
    # randomness, so the two checkouts sign the same objects with different
    # signatures, and the generation record listing them differs too.
    def objects(where: Path) -> tuple[dict[str, bytes], dict[str, int]]:
        same, signed = {}, {"sig": 0, "generation": 0}
        for p in (where / "objects").glob("*.cbor"):
            data = p.read_bytes()
            kind = kind_of(data)
            if kind in signed:
                signed[kind] += 1
            else:
                same[p.name] = data
        return same, signed
    long_lived, fresh = objects(corpora.child), objects(corpora.fresh)
    assert sorted(long_lived[0]) == sorted(fresh[0]), set(long_lived[0]) ^ set(fresh[0])
    assert long_lived == fresh

    def lock(where: Path) -> dict:
        held = corpora.lock(where)
        held["corpus"]["generation"].pop("cid")
        return held
    assert lock(corpora.child) == lock(corpora.fresh)


@when("one committed object of the fresh checkout is altered")
def alter_object(corpora):
    path = corpora.lock(corpora.fresh)["publets"][0]["cid"].replace(":", "_") + ".cbor"
    target = corpora.fresh / "objects" / path
    data = bytearray(target.read_bytes())
    data[-1] ^= 0x01
    target.write_bytes(bytes(data))
    corpora.altered = target.name


@when("I build the fresh checkout", target_fixture="result")
def build_fresh(corpora):
    return corpora.pub(corpora.fresh, "build")


@then("stderr names the altered object's file")
def names_altered(corpora, result):
    assert corpora.altered in result.stderr, result.stderr
    assert "does not hash to" in result.stderr, result.stderr


@when("I import the fresh checkout's objects twice", target_fixture="imports")
def import_twice(corpora):
    return [corpora.ok(corpora.fresh, "corpus", "import").stdout for _ in range(2)]


@then("the first import added every committed object and the second none")
def imported_once(corpora, imports):
    committed = len(list((corpora.fresh / "objects").glob("*.cbor")))
    assert imports[0].startswith(f"imported {committed} object(s)"), imports[0]
    assert imports[1].startswith("imported 0 object(s)"), imports[1]
    assert imports[1].rstrip().endswith(f"{committed} already held"), imports[1]


@when("I build the child with the parent directory moved away", target_fixture="result")
def build_without_parent(corpora):
    corpora.parent.rename(corpora.parent.with_name("away"))
    try:
        return corpora.pub(corpora.child, "build")
    finally:
        corpora.parent.with_name("away").rename(corpora.parent)
