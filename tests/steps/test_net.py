"""Steps for the network features.

These start a real server and drive a real client, because the properties
under test -- what crosses the wire, and whether bytes verify on arrival --
are not observable from inside the process.
"""

from __future__ import annotations

import hashlib
import json
import socket
import subprocess
import threading
import time
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import pytest
from pytest_bdd import given, parsers, scenarios, then, when

from support.objects import author_key, cbor_map, cid_from, cid_of, head, obj, publet, text, uint
from support.signing import Key

scenarios("../features/conformance/no_have_want.feature")
scenarios("../features/scenarios/two_node_sync.feature")
scenarios("../features/conformance/signed_sync.feature")
scenarios("../features/conformance/untrusted_peer.feature")

KA = author_key("K_a")


def arr(items):
    return head(4, len(items)) + b"".join(items)


def free_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def unpack(stream: bytes) -> list[bytes]:
    """The objects of a pack or a delta (Section 2.3)."""
    objects = []
    while stream:
        size = int.from_bytes(stream[:4], "big")
        objects.append(stream[4:4 + size])
        stream = stream[4 + size:]
    return objects


def packed(objects: list[bytes]) -> bytes:
    return b"".join(len(o).to_bytes(4, "big") + o for o in objects)


class Domain:
    """A domain with one member and one generation record for each, the first
    of them its genesis. With a `publisher`, the manifest and the records are
    its and it signs the records, except that from index `forged[0]` on, the
    key `forged[1]` signs them. From index `later[0]` on, the records are
    `later[1]`'s and it signs them, whoever the publisher is. Only the records
    whose indexes are in `signed` are signed, or all of them. The manifest
    names the membership after the first `covered` records."""

    def __init__(self, runner, count: int, publisher=None, forged=None, later=None,
                 signed=None, covered=1):
        self.runner = runner
        self.publisher, self.forged, self.later = publisher, forged, later
        self.signed, self.covered = signed, covered
        self.records = []
        self.objects = [self.claim(index) for index in range(covered)]
        self.members = [cid_of(member) for member in self.objects]
        self.manifest = obj("domain", publisher.cid if publisher else KA, "2026-09-12T10:00:00Z", [
            ("label", text("physics")), ("snapshot", text(self.root())),
            ("bound", uint(1_000_000)), ("size", uint(500)),
        ])
        self.cid = cid_of(self.manifest)
        for index in range(covered):
            self.records.append(self.record(index, self.root(index + 1)))
        for _ in range(count - covered):
            self.add()

    @staticmethod
    def claim(index: int) -> bytes:
        return publet(KA, "2026-09-12T10:00:00Z", "empirical", f"claim {index}")

    def root(self, count: int | None = None) -> str:
        """The membership root of the first `count` members, or of all."""
        listed = "\n".join(sorted(self.members[:count])) + "\n"
        out = self.runner.run("pub-merkle", stdin=listed.encode())
        assert out.code == 0, out.stderr
        return out.stdout.strip()

    def add(self) -> None:
        """Another member, and the record that adds it."""
        index = len(self.records)
        member = self.claim(index)
        self.objects.append(member)
        self.members.append(cid_of(member))
        self.records.append(self.record(index, self.root()))

    def record(self, index: int, root: str, parent: bytes | None = None) -> bytes:
        before = parent or (self.records[index - 1] if index else None)
        author = self.author(index)
        return obj("generation", author.cid if author else KA, "2026-09-12T10:00:00Z", [
            ("domain", text(self.cid)), ("index", uint(index)),
            *([("parent", text(cid_of(before)))] if before else []),
            ("snapshot", text(root)), ("added", arr([text(self.members[index])])), ("removed", arr([])),
        ])

    def author(self, index: int):
        """The key whose record `index` is, or none before there is one."""
        return self.later[1] if self.later and index >= self.later[0] else self.publisher

    def write(self, store: Path) -> None:
        """A store that serves the domain: its manifest declares what it
        covers, and the records state the rest."""
        def run(*args, stdin):
            out = self.runner.run("pub-store", f"--store={store}", *args, stdin=stdin)
            assert out.code == 0, out.stderr

        for data in [*self.objects, self.manifest]:
            run("add", f"--name={cid_of(data)}", stdin=data)
        run("declare", self.cid, stdin=("\n".join(self.members[:self.covered]) + "\n").encode())
        for index, record in enumerate(self.records):
            run("generation", stdin=record)
            signer = self.forged[1] if self.forged and index >= self.forged[0] else self.author(index)
            if signer and (self.signed is None or index in self.signed):
                for data in (signer.object, *signer.rotation, signer.sign(record)):
                    run("add", f"--name={cid_of(data)}", stdin=data)


class Peer:
    """A node, reached through a relay that notes each request and may change
    what the node sends."""

    def __init__(self, bin_dir: Path, tmp_path: Path):
        self.bin_dir, self.tmp_path = bin_dir, tmp_path
        self.asked: list[str] = []
        self.tamper = None
        self.proc = None
        self.stores = 0
        peer = self

        class Relay(BaseHTTPRequestHandler):
            def do_GET(self):
                peer.asked.append(self.path)
                try:
                    with urllib.request.urlopen(peer.upstream + self.path) as answer:
                        status, body = answer.status, answer.read()
                except urllib.error.HTTPError as refused:
                    status, body = refused.code, b""
                if peer.tamper and status == 200 and ("/pack" in self.path or "/delta/" in self.path):
                    body = packed(peer.tamper(unpack(body)))
                self.send_response(status)
                self.send_header("content-length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        self.relay = ThreadingHTTPServer(("127.0.0.1", 0), Relay)
        self.base = f"http://127.0.0.1:{self.relay.server_port}"
        threading.Thread(target=self.relay.serve_forever, daemon=True).start()

    def serve(self, domain: Domain) -> None:
        """Serve `domain` as it is now, in place of what was served before."""
        self.stop()
        self.stores += 1
        store = self.tmp_path / f"source-{self.stores}.redb"
        domain.write(store)
        self.serve_store(store)

    def serve_store(self, store: Path) -> None:
        """Serve what `store` holds, in place of what was served before."""
        self.stop()
        port = free_port()
        self.upstream = f"http://127.0.0.1:{port}"
        self.proc = subprocess.Popen(
            [str(self.bin_dir / "pub-serve"), f"--store={store}", f"--bind=127.0.0.1:{port}"],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        for _ in range(100):
            try:
                with socket.create_connection(("127.0.0.1", port), timeout=0.1):
                    return
            except OSError:
                time.sleep(0.05)
        pytest.fail("server did not start")

    def stop(self) -> None:
        if self.proc:
            self.proc.kill()
            self.proc.wait(timeout=5)
            self.proc = None

    def close(self) -> None:
        self.stop()
        self.relay.shutdown()
        self.relay.server_close()


@pytest.fixture
def peer(bin_dir: Path, tmp_path: Path):
    served = Peer(bin_dir, tmp_path)
    yield served
    served.close()


def _node(peer: Peer, tmp_path: Path, domain: Domain) -> dict:
    peer.serve(domain)
    return {"peer": peer, "base": peer.base, "source": domain, "domain": domain.cid,
            "members": domain.members, "replica": tmp_path / "replica.redb"}


@given("a node serving a domain of five objects", target_fixture="node")
def serving_node(runner, peer, tmp_path: Path):
    return _node(peer, tmp_path, Domain(runner, 5, publisher=Key("the publisher")))


@given(parsers.parse("a node serving a domain of five objects whose records are {how}"),
       target_fixture="node")
def serving_signed_node(runner, peer, tmp_path: Path, how: str):
    publisher, other = Key("the publisher"), Key("someone else")
    pretender = Key("a pretender", rotates=publisher)
    # The publisher did not sign this rotation: the first signature is its.
    del pretender.rotation[1]
    source = {
        "signed": {"publisher": publisher},
        "signed by nobody": {"publisher": publisher, "signed": ()},
        "signed by nobody, and covered by its manifest": {"publisher": publisher, "signed": (), "covered": 5},
        "signed from the third on": {"publisher": publisher, "signed": range(2, 5)},
        "signed by nobody but a stranger, who signs the last":
            {"publisher": publisher, "signed": (4,), "later": (4, other)},
        "forged from the third": {"publisher": publisher, "forged": (2, other)},
        "all signed by another key than its manifest's": {"publisher": publisher, "later": (0, other)},
        "all signed by a key that only says it rotates the publisher's":
            {"publisher": publisher, "later": (0, pretender)},
        "signed from the third by another key": {"publisher": publisher, "later": (2, other)},
        "signed from the third by a key that rotates the publisher's":
            {"publisher": publisher, "later": (2, Key("the next", rotates=publisher))},
        "all signed by a key that rotates the publisher's":
            {"publisher": publisher, "later": (0, Key("the next", rotates=publisher))},
        "signed from the third by a key linked to the publisher's":
            {"publisher": publisher, "later": (2, Key("the next", links=publisher))},
        "signed from the third by a key linked to the publisher's by the publisher alone":
            {"publisher": publisher,
             "later": (2, Key("the next", links=publisher, link_signers=("from",)))},
        "signed from the third by a key linked to the publisher's by itself alone":
            {"publisher": publisher,
             "later": (2, Key("the next", links=publisher, link_signers=("to",)))},
        "signed from the third by a key its manifest does not name": {"later": (2, publisher)},
    }[how]
    return _node(peer, tmp_path, Domain(runner, 5, **source))


@given("a node serving a domain of one object that a replica holds", target_fixture="node")
def replicated_node(runner, peer, tmp_path: Path):
    node = _node(peer, tmp_path, Domain(runner, 1, publisher=Key("the publisher")))
    out = _pub_sync(runner, node)
    assert out.code == 0, out.stderr
    node["held"] = _held(runner, node)
    peer.asked.clear()
    return node


@given(parsers.parse("the domain gained {n:d} generations since"))
def domain_grew(node, n: int):
    for _ in range(n):
        node["source"].add()
    node["peer"].serve(node["source"])


@given("a replica that holds all of it but the genesis and its member")
def replica_without_genesis(runner, node):
    """What the 0.6 client left: it asked for what came after generation 0."""
    source = node["source"]
    for data in [*source.objects[1:], *source.records[1:]]:
        out = runner.run("pub-store", f"--store={node['replica']}", "add",
                         f"--name={cid_of(data)}", stdin=data)
        assert out.code == 0, out.stderr


def _serve_replica(runner, tmp_path: Path, node, *options) -> None:
    """Synchronize, and serve the replica in place of the node. The client's
    replica is another one from then on."""
    out = _pub_sync(runner, node, *options)
    assert out.code == 0, out.stderr
    node["peer"].serve_store(node["replica"])
    node["replica"] = tmp_path / "second.redb"


@given("a replica of it that is served")
def served_replica(runner, tmp_path: Path, node):
    _serve_replica(runner, tmp_path, node)


@given("a replica of it that is declared and served")
def declared_replica(runner, tmp_path: Path, node):
    _serve_replica(runner, tmp_path, node, "--declare")


@given("the node now serves a generation that follows another history")
def another_history(node):
    source = node["source"]
    source.add()
    source.records[1] = source.record(1, source.root(), parent=b"another genesis")
    node["peer"].serve(source)


@given(parsers.parse("the node sends {what}"))
def lying_node(runner, node, what: str):
    source = node["source"]
    stranger = publet(KA, "2026-09-12T11:00:00Z", "empirical", "nobody declared this")
    wrong_root = source.record(4, cid_of(b"another membership"))
    other_root = runner.run("pub-merkle", stdin=(cid_of(stranger) + "\n").encode()).stdout.strip()
    other_genesis = obj("generation", KA, "2026-09-12T10:00:00Z", [
        ("domain", text(source.cid)), ("index", uint(0)), ("snapshot", text(other_root)),
        ("added", arr([text(cid_of(stranger))])), ("removed", arr([])),
    ])
    node["peer"].tamper = {
        "all but one member": lambda sent: [o for o in sent if o != source.objects[2]],
        "an object no record adds": lambda sent: [*sent, stranger],
        "all but one record": lambda sent: [o for o in sent if o != source.records[2]],
        "a record that declares another membership":
            lambda sent: [wrong_root if o == source.records[4] else o for o in sent],
        "no manifest": lambda sent: [o for o in sent if o != source.manifest],
        "a history of other objects": lambda sent: [source.manifest, other_genesis, stranger],
        "two records of one generation":
            lambda sent: [*sent, source.record(4, cid_of(b"another membership"))],
    }[what]


def _pub_sync(runner, node, *options):
    return runner.run("pub-sync", f"--peer={node['base']}", f"--domain={node['domain']}",
                      f"--store={node['replica']}", *options)


def _held(runner, node) -> list[str]:
    listed = runner.run("pub-store", f"--store={node['replica']}", "list")
    assert listed.code == 0, listed.stderr
    return listed.lines


@when("a client synchronizes", target_fixture="result")
def client_syncs(runner, node):
    return _pub_sync(runner, node)


@when(parsers.parse("a client synchronizes to generation {n:d}"), target_fixture="result")
def client_syncs_to(runner, node, n: int):
    return runner.run("pub-sync", f"--peer={node['base']}", f"--domain={node['domain']}",
                      f"--store={node['replica']}", f"--to={n}")


@when(parsers.parse('a client synchronizes with "{command}"'), target_fixture="result")
def client_syncs_with(runner, node, command: str):
    if command == "pub-sync":
        return _pub_sync(runner, node)
    assert runner.run("pub", "init").code == 0
    node["replica"] = runner.cwd / ".publet" / "objects.redb"
    node["held"] = _held(runner, node)
    return runner.run("pub", "sync", f"--peer={node['base']}", f"--domain={node['domain']}")


@when("a client synchronizes from the replica", target_fixture="result")
def client_syncs_from_replica(runner, node):
    return _pub_sync(runner, node)


@when(parsers.parse("a client that takes {n:d} bytes synchronizes"), target_fixture="result")
def client_with_limit_syncs(runner, node, n: int):
    return _pub_sync(runner, node, f"--max-pack={n}")


@when(parsers.parse("a proof about {what} is requested"), target_fixture="proof")
def request_proof(runner, node, what: str):
    member = {"the first member": node["members"][0], "the last member": node["members"][-1],
              "an object that no record adds": cid_of(b"never published")}[what]
    out = runner.pipeline([f"curl -sS {node['base']}/pub/v1/domain/{node['domain']}/proof/{member}"])
    return {"member": member, "answer": json.loads(out.stdout)}


@when("the declared set is requested", target_fixture="result")
def request_set(runner, node):
    return runner.pipeline([f"curl -sS {node['base']}/pub/v1/set"])


@when("the first member is fetched by identifier", target_fixture="result")
def fetch_first(runner, node):
    return runner.pipeline(
        [f"curl -sS {node['base']}/pub/v1/object/{node['members'][0]}"]
    )


@when("an object that was never published is fetched", target_fixture="result")
def fetch_absent(runner, node):
    missing = cid_of(b"never published")
    return runner.pipeline(
        [f"curl -sS -o /dev/null -w '%{{http_code}}' {node['base']}/pub/v1/object/{missing}"]
    )


@when(parsers.parse("the domain's {route} is requested"), target_fixture="result")
def request_route(runner, node, route: str):
    return runner.pipeline(
        [f"curl -sS -o /dev/null -w '%{{http_code}}' {node['base']}/pub/v1/domain/{node['domain']}/{route}"]
    )


@when("the checkpoints are requested", target_fixture="result")
def request_checkpoints(runner, node):
    return runner.pipeline(
        [f"curl -sS {node['base']}/pub/v1/domain/{node['domain']}/checkpoints"]
    )


def accepting_routes() -> list[str]:
    """The paths of the routes in the served route table that accept a body
    (a POST), read from the source that declares them."""
    source = Path(__file__).resolve().parents[2] / "crates/publet-net/src/server.rs"
    routes = [line.strip() for line in source.read_text().splitlines()
              if line.strip().startswith(".route(")]
    assert routes, "the server declares no route"
    return [route.split('"')[1] for route in routes if "post(" in route]


@when("I read which routes the node serves accept a body")
def read_accepting_routes(pubtest_ctx):
    pubtest_ctx.attempt(accepting_routes)


@then("the requests carry the domain identifier")
def requests_carry_domain(result, node):
    assert result.code == 0, result.stderr
    asked = node["peer"].asked
    assert asked and all(node["domain"] in path for path in asked), asked


@then("no request carries any other identifier")
def no_other_identifiers(node):
    for path in node["peer"].asked:
        assert "pub:" not in path.replace(node["domain"], ""), path


@then("the node was asked for its checkpoints and one delta, and nothing else")
def two_requests(node):
    base = f"/pub/v1/domain/{node['domain']}"
    head = len(node["source"].records) - 1
    assert node["peer"].asked == [f"{base}/checkpoints", f"{base}/delta/0/{head}"]


@then("the replica holds every member of the domain")
def replica_is_whole(runner, node, result):
    assert result.code == 0, result.stderr
    assert set(node["source"].members) <= set(_held(runner, node))


@then("the replica holds the genesis")
def replica_has_genesis(runner, node):
    assert cid_of(node["source"].records[0]) in _held(runner, node)


@then("the replica holds what it held before")
def replica_unchanged(runner, node):
    assert _held(runner, node) == node["held"]


@then(parsers.parse("the replica holds {n:d} objects"))
def replica_holds(runner, node, n: int):
    held = _held(runner, node)
    assert len(held) == n, held


@then("every stored object verifies against its identifier")
def replica_scan_clean(runner, node):
    scanned = runner.run("pub-store", f"--store={node['replica']}", "scan")
    assert scanned.code == 0, scanned.stdout


def root_from(member: str, index: int, size: int, path: list[str]) -> bytes:
    """The root of the tree of `size` members (RFC 6962, 2.1.1) that `path`
    leads to from `member` at `index`: this suite's own reading of it, apart
    from the program's."""
    if size == 1:
        assert not path
        return hashlib.sha256(b"\0" + member.encode()).digest()
    half = 1 << ((size - 1).bit_length() - 1)
    beside = bytes.fromhex(path[-1])
    if index < half:
        left, right = root_from(member, index, half, path[:-1]), beside
    else:
        left, right = beside, root_from(member, index - half, size - half, path[:-1])
    return hashlib.sha256(b"\1" + left + right).digest()


@then(parsers.parse("it proves that the object is {finding}"))
def proof_holds(node, proof, finding: str):
    answer, member = proof["answer"], proof["member"]
    assert answer["finding"] == finding, answer
    size = len(node["members"])
    assert answer["size"] == size
    if finding == "present":
        shown = [{**answer, "member": member}]
    else:
        before, after = answer["before"], answer["after"]
        shown = [side for side in (before, after) if side]
        # Neighbours in a sorted tree, or the end of it, with nothing between.
        assert before is None or before["member"] < member
        assert after is None or member < after["member"]
        assert (after["index"] if after else size) == (before["index"] if before else -1) + 1
    for side in shown:
        root = root_from(side["member"], side["index"], size, side["path"])
        assert cid_from(root) == node["source"].root()


@then("it names the served domain")
def set_names_domain(result, node):
    assert node["domain"] in result.stdout


@then("it verifies against the identifier requested")
def fetched_verifies(runner, node, result):
    verified = runner.run(
        "pub-verify", f"--cid={node['members'][0]}", stdin=result.out
    )
    assert verified.code == 0, verified.stderr


@then("the request fails with a not-found status")
def fetch_is_not_found(result):
    assert result.stdout.strip() == "404", result.stdout


@then("they are exponentially spaced below the head")
def checkpoints_spaced(result):
    points = [int(line) for line in result.lines if line.strip()]
    assert points, result.stdout
    gaps = {4 - p for p in points}
    assert gaps <= {1, 2, 4, 8, 16}, gaps


@then("it is refused, and nothing is stored")
def sync_refused(runner, result, node):
    assert result.code != 0, (result.stdout, result.stderr)
    assert "refused, so nothing was stored" in result.stderr, result.stderr
    # A workspace holds an object of its own from the start.
    assert _held(runner, node) == node.get("held", [])
