@porcelain @must-4.4 @must-10.5
Feature: A key a KMS holds signs through a request, and a key is succeeded
  New keys are ML-DSA-87. `pub key new --kms` registers a key a KMS holds,
  never making one: `author` names its key object, and no secret comes to
  this machine. It signs in two steps: `pub sign --prepare` prints
  pubsign's sign request, the KMS signs its mu, and `pub sign --attach`
  stores the signature only once it verifies. `pub key succeed` moves a
  workspace to a new key, which the current key signs at once. A stand-in
  KMS here is Python's cryptography, signing mu, not publet's code.

  @rule:publet-cli.sign.new-key
  Rule: A new local key is ML-DSA-87, named by sha2-384

    Scenario: A new local key is ML-DSA-87, named by sha2-384
      Given a workspace
      When I run pub key "sign --generate-key --principal=human"
      Then it succeeds
      And the workspace's author is an "mldsa87" key named by "sha2-384"

  @rule:publet-cli.sign.kms-registered
  Rule: A KMS key is registered without a secret, only where there is no key yet, and only if it is an ML-DSA-87 key

    Scenario: A KMS key is registered, and no secret is made
      Given a workspace
      And an ML-DSA-87 key a KMS holds
      When I register the KMS key
      Then it succeeds
      And the workspace's author is the KMS key
      And the workspace holds no secret
      And the workspace's key-ref is the KMS key version

    Scenario: Registering a KMS key over a key the workspace has is refused
      Given a workspace with a local key, and a claim it composed
      And an ML-DSA-87 key a KMS holds
      When I register the KMS key
      Then it fails
      And stderr mentions "pub key succeed --kms"

    Scenario: A file that is not an ML-DSA-87 public key is refused
      Given a workspace
      And a file of 32 bytes posing as a KMS key's public key
      When I register the KMS key
      Then it fails
      And stderr mentions "not an ML-DSA-87 public key"

  @rule:publet-cli.sign.kms-request
  Rule: A KMS key signs a prepared request, and the signature is stored only once it verifies

    Scenario: A KMS key signs an object through a prepared request
      Given a workspace whose author is a KMS key, and a claim it composed
      When I prepare the claim's "authored" signature, the KMS signs its mu, and I attach it
      Then it succeeds
      And reading the claim as JSON gives the signature "verified"

    Scenario: A prepared request is pubsign's, its mu over the signed message
      Given a workspace whose author is a KMS key, and a claim it composed
      When I run pub key "sign --prepare --purpose=authored --target={claim}"
      Then it succeeds
      And the request names the claim, the purpose and the KMS key, with a mu this suite computed

    Scenario: A signature of other bytes is not attached, and nothing is stored
      Given a workspace whose author is a KMS key, and a claim it composed
      When I prepare the claim's "authored" signature, the KMS signs other bytes, and I attach it
      Then it fails
      And stderr mentions "nothing was stored"
      And reading the claim as JSON gives the signature "missing"

  @rule:publet-cli.sign.kms-or-local
  Rule: A KMS key does not sign locally, and a local key does not prepare a request

    Scenario: A KMS key does not sign locally
      Given a workspace whose author is a KMS key, and a claim it composed
      When I run pub key "sign --purpose=authored --target={claim}"
      Then it fails
      And stderr mentions "held in a KMS"

    Scenario: A local key does not prepare
      Given a workspace with a local key, and a claim it composed
      When I run pub key "sign --prepare --purpose=authored --target={claim}"
      Then it fails
      And stderr mentions "--prepare is for a key a KMS holds"

  @rule:publet-cli.sign.succeeded
  Rule: A local key is succeeded by a new key, and both sign the rotation

    Scenario: A local key is succeeded by a new ML-DSA-87 key, signed by both
      Given a workspace with a local key, and a claim it composed
      When I run pub key "key succeed --principal=human"
      Then it succeeds
      And the workspace's author is an "mldsa87" key named by "sha2-384"
      And the new key rotates the old one, signed by both for "rotation"

    Scenario: A local key is succeeded by a KMS key, which signs its half afterwards
      Given a workspace with a local key, and a claim it composed
      And an ML-DSA-87 key a KMS holds
      When I succeed the workspace's key with the KMS key
      Then it succeeds
      And it prints "pending  the new key's own signature, by the KMS"
      And the workspace's author is the KMS key
      And the new key rotates the old one, signed by the old key alone
      When I prepare the new key's "rotation" signature, the KMS signs its mu, and I attach it
      Then it succeeds
      And the new key rotates the old one, signed by both for "rotation"

  @rule:publet-cli.sign.legacy-warning
  Rule: Signing with a legacy key warns and names the way off it, and signing with an ML-DSA-87 key does not

    Scenario: Signing with a legacy Ed25519 key warns, and names the way off it
      Given a workspace with a legacy Ed25519 key, and a claim it composed
      When I run pub key "sign --purpose=authored --target={claim}"
      Then it succeeds
      And stderr mentions "legacy ed25519 key"
      And stderr mentions "pub key succeed"
      And reading the claim as JSON gives the signature "legacy"

    Scenario: Signing with an ML-DSA-87 key gives no warning
      Given a workspace with a local key, and a claim it composed
      When I run pub key "sign --purpose=authored --target={claim}"
      Then it succeeds
      And stderr does not mention "warning"

  @rule:publet-cli.sign.signer
  Rule: With PUB_SIGNER, a KMS key signs every object a build makes, and a signer that fails or signs other bytes signs none

    Scenario: With PUB_SIGNER, a KMS key signs everything pub build --sign makes
      Given a workspace whose author is a KMS key, and a source tree
      And PUB_SIGNER names a program that has the KMS sign each request's mu
      When I run pub key "build --sign publets"
      Then it succeeds
      And every object the build made carries an "authored" signature by the KMS key, checked here

    Scenario: A signer whose signature is over other bytes is refused, and nothing is signed
      Given a workspace whose author is a KMS key, and a source tree
      And PUB_SIGNER names a program that has the KMS sign other bytes
      When I run pub key "build --sign publets"
      Then it fails
      And stderr mentions "nothing was stored"
      And no object carries a signature by the KMS key

    Scenario: A signer that fails is refused, and nothing is signed
      Given a workspace whose author is a KMS key, and a source tree
      And PUB_SIGNER names a program that exits 1
      When I run pub key "build --sign publets"
      Then it fails
      And stderr mentions "PUB_SIGNER"
      And no object carries a signature by the KMS key

    Scenario: A leftover local secret beside a KMS key never signs as the KMS key
      Given a workspace whose author is a KMS key, a leftover local secret, and a source tree
      And PUB_SIGNER names a program that has the KMS sign each request's mu
      When I run pub key "build --sign publets"
      Then it succeeds
      And every object the build made carries an "authored" signature by the KMS key, checked here

  @rule:publet-cli.sign.no-signer
  Rule: Without PUB_SIGNER, a KMS key does not sign a build, and a leftover local secret does not sign in its place

    Scenario: Without PUB_SIGNER, a KMS key does not sign a build, and says how it could
      Given a workspace whose author is a KMS key, and a source tree
      When I run pub key "build --sign publets"
      Then it fails
      And stderr mentions "set PUB_SIGNER"

    Scenario: A leftover local secret beside a KMS key does not sign without PUB_SIGNER
      Given a workspace whose author is a KMS key, a leftover local secret, and a source tree
      When I run pub key "build --sign publets"
      Then it fails
      And stderr mentions "set PUB_SIGNER"
      And no object carries a signature by the KMS key
