"""Ed25519 keys and detached signatures, made without publet's code.

A scenario about signatures needs objects signed the way Section 4.4 says,
so that what is checked is the implementation against the specification, and
not the implementation against itself.
"""

from __future__ import annotations

import hashlib

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.asymmetric.mldsa import MLDSA87PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

from support.objects import cid_of, head, obj, text

CREATED = "2026-11-03T00:00:00Z"


def bstr(data: bytes) -> bytes:
    return head(2, len(data)) + data


class Key:
    """A key named by `seed`, with its `key` object (Section 10.1)."""

    def __init__(self, seed: str, principal: str | None = "human", rotates: Key | None = None,
                 links: Key | None = None, link_signers: tuple[str, ...] = ("from", "to")):
        self.private = Ed25519PrivateKey.from_private_bytes(hashlib.sha256(seed.encode()).digest())
        public = self.private.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
        fields = [("alg", text("ed25519")), ("pubkey", bstr(public))]
        if principal is not None:
            fields.append(("principal", text(principal)))
        if rotates is not None:
            fields.append(("rotates", text(rotates.cid)))
        self.object = obj("key", cid_of(public), CREATED, fields)
        self.cid = cid_of(self.object)
        # Both keys sign a rotation (Section 10.5).
        self.rotation = [] if rotates is None else [
            rotates.object, *(key.sign(self.object, "rotation") for key in (rotates, self))
        ]
        # A key made without `rotates` continues `links` by a key link
        # (Section 10.5): an object it authors naming both keys, which both
        # sign for "rotation" -- or only those `link_signers` names.
        if links is not None:
            self.link = obj("key-link", self.cid, CREATED, [
                ("from", text(links.cid)), ("to", text(self.cid)),
            ])
            signers = {"from": links, "to": self}
            self.rotation = [links.object, self.link,
                             *(signers[name].sign(self.link, "rotation") for name in link_signers)]

    def sign(self, target: bytes, purpose: str = "authored", value: bytes | None = None) -> bytes:
        """A `sig` object over `target`, or with `value` as its signature instead."""
        message = b"pub/v1/sig\x00" + purpose.encode() + b"\x00" + target
        return obj("sig", self.cid, CREATED, [
            ("target", text(cid_of(target))), ("alg", text("ed25519")),
            ("value", bstr(value if value is not None else self.private.sign(message))),
            ("purpose", text(purpose)),
        ])


def workspace_signer(secret: str):
    """The algorithm and private key of a secret as `pub sign` keeps it in
    `.publet/signing.key`: `mldsa87:<hex>`, or hexadecimal alone for a
    legacy Ed25519 secret."""
    alg, _, hexed = secret.strip().rpartition(":")
    seed = bytes.fromhex(hexed)
    if alg == "mldsa87":
        return alg, MLDSA87PrivateKey.from_seed_bytes(seed)
    assert alg == "", f"an algorithm this suite does not know: {alg}"
    return "ed25519", Ed25519PrivateKey.from_private_bytes(seed)
