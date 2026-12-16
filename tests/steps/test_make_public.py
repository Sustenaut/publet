"""Steps for `pub make-public`.

A project is the scenario's scratch directory: a pubrules.json with a
`publishing` block, an `objects/` directory holding what the project has
signed (made here with support/signing.py, not with publet's code), and the
publisher's secret in `.publet/signing.key`.
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey

from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import cbor_map, cid_of, head, obj, relation, text, uint
from support.signing import Key, bstr

scenarios("../features/porcelain/make_public.feature")

CREATED = "2026-11-03T00:00:00Z"
OTHER = "https://storage.example.test/other"


class Project:
    def __init__(self, root: Path):
        self.root = root
        self.keys: dict[str, Key] = {}
        self.records: dict[str, str] = {}
        self.objects = root / "objects"
        self.objects.mkdir()

    def key(self, name: str) -> Key:
        if name not in self.keys:
            self.keys[name] = Key(name)
            self.put(self.keys[name].object)
        return self.keys[name]

    def put(self, data: bytes, directory: Path | None = None) -> str:
        cid = cid_of(data)
        (directory or self.objects).joinpath(cid.replace(":", "_") + ".cbor").write_bytes(data)
        return cid

    def sign(self, name: str, author: str, data: bytes) -> None:
        key = self.key(author)
        self.records[name] = self.put(data)
        self.put(key.sign(data))

    def config(self) -> dict:
        return json.loads((self.root / "pubrules.json").read_text())

    def write_config(self, config: dict) -> None:
        (self.root / "pubrules.json").write_text(json.dumps(config, indent=2))

    def secret(self, name: str) -> None:
        raw = self.key(name).private.private_bytes_raw()
        (self.root / ".publet").mkdir(exist_ok=True)
        (self.root / ".publet" / "signing.key").write_text(raw.hex())

    @property
    def list_path(self) -> Path:
        return self.root / "published.json"

    def entries(self) -> list[dict]:
        return json.loads(self.list_path.read_text())["published"]


def scope() -> bytes:
    return text("unconditional")


def claim(author: str, content: str, cls: str, depends: list[str]) -> bytes:
    return obj("claim.prose", author, CREATED, [
        ("class", text(cls)), ("lang", text("en")), ("content", text(content)),
        ("scope", scope()),
        ("depends", head(4, len(depends)) + b"".join(text(d) for d in depends)),
    ])


@given(parsers.parse('a project whose publishing block lists the publisher "{name}"'), target_fixture="project")
def a_project(scratch, name):
    p = Project(scratch)
    p.write_config({"kind": "content", "publishing": {
        "version": 1,
        "tenants": [{"name": "example", "private": True}, {"name": "example-public", "private": False}],
        "publishers": [p.key(name).cid],
        "objects": ["objects"],
    }})
    p.secret(name)
    return p


@given(parsers.parse('the author "{author}" has signed the definition "{name}"'))
def a_definition(project, author, name):
    project.sign(name, author, claim(project.key(author).cid, f"{name} is a term", "definitional", []))


@given(parsers.parse('the author "{author}" has signed the claim "{name}" depending on "{dep}"'))
def a_claim(project, author, name, dep):
    data = claim(project.key(author).cid, f"{name} rests on {dep}", "definitional", [project.records[dep]])
    project.sign(name, author, data)


@given(parsers.parse('the author "{author}" has signed a "{kind}" relation "{name}" from "{frm}" to "{to}"'))
def a_relation(project, author, kind, name, frm, to):
    data = relation(project.key(author).cid, CREATED, kind, project.records[frm], project.records[to])
    project.sign(name, author, data)


@given(parsers.parse('the project holds the PDF "{name}" in its blobs directory'))
def a_pdf(project, name):
    blobs = project.root / "papers"
    blobs.mkdir(exist_ok=True)
    data = b"%PDF-1.7\n" + name.encode() + b"\n%%EOF\n"
    (blobs / f"{name.lower()}-paper.pdf").write_bytes(data)
    project.records[name] = cid_of(data)
    project.sizes = {**getattr(project, "sizes", {}), name: len(data)}
    config = project.config()
    config["publishing"]["blobs"] = ["papers"]
    project.write_config(config)


@given(parsers.parse('the author "{author}" has signed the claim "{name}" whose data is "{blob}"'))
def a_data_claim(project, author, name, blob):
    data = obj("claim.prose", project.key(author).cid, CREATED, [
        ("class", text("archival")), ("lang", text("en")), ("content", text(f"{name} is a paper's file")),
        ("scope", scope()), ("depends", head(4, 0)),
        ("data", cbor_map([("media", text("application/pdf")), ("ref", text(project.records[blob])),
                           ("size", uint(project.sizes[blob]))])),
    ])
    project.sign(name, author, data)


@given(parsers.parse('the author "{author}" has signed the claim "{name}" whose medium is "{blob}"'))
def a_medium_claim(project, author, name, blob):
    data = obj("claim.prose", project.key(author).cid, CREATED, [
        ("class", text("attributive")), ("lang", text("en")), ("content", text(f"{name} is read from a paper")),
        ("scope", scope()), ("depends", head(4, 0)),
        ("medium", cbor_map([("media", text("application/pdf")), ("ref", text(project.records[blob])),
                             ("size", uint(project.sizes[blob]))])),
    ])
    project.sign(name, author, data)


@then(parsers.parse('the list publishes "{name}" as content named from its identifier with "{ext}"'))
def content_named(project, name, ext):
    (entry,) = project.entries()
    first = entry["files"][0]
    assert first == {"cid": project.records[name], "role": "content",
                     "name": project.records[name].replace(":", "_") + ext}, first


@then(parsers.parse('the checkout does not carry "{name}"'))
def not_carried(project, name):
    stem = project.records[name].replace(":", "_")
    assert not list((project.root / "published" / "objects").glob(stem + "*"))


@given(parsers.parse('"{name}" is made public'))
def made_public(project, runner, name):
    done = runner.run("pub", "make-public", project.records[name], "--yes")
    assert done.code == 0, done.stdout + done.stderr


@given(parsers.parse("the project names another corpus whose public objects hold \"{name}\""))
def elsewhere(project, name):
    other = project.root / "other"
    other.mkdir(exist_ok=True)
    cid = project.records[name]
    (other / (cid.replace(":", "_") + ".cbor")).write_bytes((project.objects / (cid.replace(":", "_") + ".cbor")).read_bytes())
    config = project.config()
    config["publishing"]["elsewhere"] = [{"url": OTHER, "objects": "other"}]
    project.write_config(config)


@given(parsers.parse("the secret at hand is the key \"{name}\"'s"))
def secret(project, name):
    project.secret(name)


@given("the project's pubrules.json has no publishing block")
def no_block(project):
    config = project.config()
    del config["publishing"]
    project.write_config(config)


@given(parsers.parse('the carried copy of "{name}" is altered'))
def altered(project, name):
    path = project.root / "published" / "objects" / (project.records[name].replace(":", "_") + ".cbor")
    path.write_bytes(path.read_bytes() + b"\x00")


@given(parsers.parse('the project no longer lists "{old}" but "{new}"'))
def relisted(project, old, new):
    config = project.config()
    config["publishing"]["publishers"] = [project.key(new).cid]
    project.write_config(config)


@given("the list's two entries are swapped")
def swapped(project):
    doc = json.loads(project.list_path.read_text())
    doc["published"].reverse()
    project.list_path.write_text(json.dumps(doc))


KEY_REF = ("projects/p/locations/europe-north1/keyRings/release-keys/"
           "cryptoKeys/release-test-schryer/cryptoKeyVersions/1")

# The program a release Job names in $PUB_SIGNER, standing in for the
# engine and Cloud KMS: it signs the mu of the request on its stdin.
SIGNER = """import json, sys
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey
key = MLDSA87PrivateKey.from_seed_bytes(bytes.fromhex(open(sys.argv[1]).read()))
print(key.sign_mu(bytes.fromhex(json.load(sys.stdin)["mu"])).hex())
"""


def _kms_workspace(project, monkeypatch, name: str, listed: bool) -> None:
    private = MLDSA87PrivateKey.generate()
    public = private.public_key().public_bytes_raw()
    key = obj("key", cid_of(public), CREATED, [
        ("alg", text("mldsa87")), ("pubkey", bstr(public)), ("principal", text("organization"))])
    cid = project.put(key)
    project.kms = (name, cid, private.public_key())
    if listed:
        config = project.config()
        config["publishing"]["publishers"] = [cid]
        project.write_config(config)
    publet = project.root / ".publet"
    (publet / "signing.key").unlink()
    (publet / "config").write_text(f"author={cid}\nkey-ref={KEY_REF}\n")
    (project.root / "kms.seed").write_text(private.private_bytes_raw().hex())
    (project.root / "kms-signer.py").write_text(SIGNER)
    program = project.root / "kms-signer"
    program.write_text(f"#!/bin/sh\nexec {sys.executable} {project.root / 'kms-signer.py'} "
                       f"{project.root / 'kms.seed'}\n")
    program.chmod(0o755)
    monkeypatch.setenv("PUB_SIGNER", str(program))


@given(parsers.parse('the project lists the publisher "{name}", whose key a KMS holds, '
                     'and PUB_SIGNER has it sign'))
def kms_publisher(project, monkeypatch, name):
    _kms_workspace(project, monkeypatch, name, listed=True)


@given("the workspace's key is a KMS key the project does not list, and PUB_SIGNER has it sign")
def kms_unlisted(project, monkeypatch):
    _kms_workspace(project, monkeypatch, "stranger", listed=False)


@then(parsers.parse('the published annotation carries a signature by "{who}" that verifies here'))
def kms_signed(project, who):
    name, cid, public = project.kms
    assert name == who
    (entry,) = project.entries()
    carried = project.root / "published" / "objects"
    flag = (carried / (entry["published"].replace(":", "_") + ".cbor")).read_bytes()
    sigs = [f.read_bytes() for f in carried.glob("*.cbor")
            if text("sig") in f.read_bytes() and text(entry["published"]) in f.read_bytes()
            and text(cid) in f.read_bytes()]
    assert len(sigs) == 1, len(sigs)
    value = sigs[0].split(text("value"))[1]
    # The value is a CBOR byte string of an ML-DSA-87 signature's length.
    assert value[:3] == b"\x59\x12\x13", value[:3]
    public.verify(value[3:3 + 4627], b"pub/v1/sig\x00authored\x00" + flag)


@when(parsers.parse('I make "{name}" public with "{flag}"'))
def make_public(project, runner, name, flag):
    runner.act("pub", "make-public", project.records[name], flag)


@when(parsers.parse('I make an unknown identifier public with "{flag}"'))
def make_unknown(runner, flag):
    runner.act("pub", "make-public", cid_of(b"nothing this project holds"), flag)


@when(parsers.parse("I run make-public with {args}"))
def run_with(runner, project, args):
    import shlex  # noqa: PLC0415
    words = [] if args == "nothing" else shlex.split(args)
    words = [project.records.get(w, w) for w in words]
    runner.act("pub", "make-public", *words)


@given(parsers.parse('the publishing block\'s "{key}" is {value}'))
def block_key(project, key, value):
    config = project.config()
    config["publishing"][key] = json.loads(value)
    project.write_config(config)


@given(parsers.parse('the author "{author}" has signed the claim "{name}" citing "{cited}" as evidence'))
def an_evidence_claim(project, author, name, cited):
    data = obj("claim.prose", project.key(author).cid, CREATED, [
        ("class", text("empirical")), ("lang", text("en")), ("content", text(f"{name} rests on {cited}")),
        ("scope", scope()), ("depends", head(4, 0)),
        ("evidence", head(4, 1) + cbor_map([("kind", text("claim")), ("ref", text(project.records[cited]))])),
    ])
    project.sign(name, author, data)


@given(parsers.parse('the author "{author}" has written the definition "{name}" without signing it'))
def unsigned(project, author, name):
    project.records[name] = project.put(claim(project.key(author).cid, f"{name} is a term", "definitional", []))


@given("the list's entry is repeated")
def repeated(project):
    doc = json.loads(project.list_path.read_text())
    doc["published"].append(doc["published"][0])
    project.list_path.write_text(json.dumps(doc))


@when("I verify the list")
def verify(runner):
    runner.act("pub", "make-public", "--verify")


@when("I verify the list as JSON")
def verify_json(runner):
    runner.act("pub", "make-public", "--verify", "--json")


@then(parsers.parse('stderr mentions the identifier of "{name}"'))
def mentions(project, pubtest_ctx, name):
    assert project.records[name] in pubtest_ctx.outcome.stderr


@then("no list was written")
def no_list(project):
    assert not project.list_path.exists()
    assert not (project.root / "published").exists()


@then(parsers.parse('the list publishes "{name}", flagged by a published annotation of "{same}" signed by "{who}"'))
def listed(project, name, same, who):
    (entry,) = project.entries()
    assert entry["record"] == project.records[name]
    flag = (project.root / "published" / "objects" / (entry["published"].replace(":", "_") + ".cbor")).read_bytes()
    assert cid_of(flag, "sha2-384") == entry["published"]
    assert text("published") in flag and text(project.records[same]) in flag and text(project.key(who).cid) in flag
    assert entry["files"][-1] == {"cid": entry["published"], "role": "published",
                                  "name": entry["published"].replace(":", "_") + ".cbor"}


@then(parsers.parse('the checkout carries "{name}", its signature, its author\'s key and its published annotation'))
def carries(project, name):
    (entry,) = project.entries()
    roles = [f["role"] for f in entry["files"]]
    assert roles == ["key", "record", "signature", "key", "signature", "published"], roles
    for f in entry["files"]:
        path = project.root / "published" / "objects" / (f["cid"].replace(":", "_") + ".cbor")
        assert cid_of(path.read_bytes(), f["cid"].split(":")[1]) == f["cid"]


@then(parsers.re(r'the list publishes (?P<names>"[^"]+"(?: then "[^"]+")+)'))
def listed_in_order(project, names):
    wanted = [project.records[n.strip('"')] for n in names.split(" then ")]
    assert [e["record"] for e in project.entries()] == wanted


@then(parsers.parse('the lookups name "{name}", needed by "{by}", in "{tenant}" and in "{url}"'))
def lookups(project, pubtest_ctx, name, by, tenant, url):
    doc = json.loads(pubtest_ctx.outcome.stdout)
    assert doc["schema"] == "pub.make-public/1" and doc["ok"] is True
    (lookup,) = doc["lookups"]
    assert lookup["cid"] == project.records[name] and lookup["needed_by"] == project.records[by]
    starts = [a.split("/f/")[0] for a in lookup["addresses"]]
    assert starts == [tenant, url], starts
