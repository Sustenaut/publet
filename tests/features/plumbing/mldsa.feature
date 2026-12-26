@plumbing @must-4.4
Feature: ML-DSA-87 signs new work, and a key held elsewhere signs through a request
  New keys sign with ML-DSA-87 (FIPS 204, the empty context string). A key
  held in a KMS never sees the object: pub-sign prepares pubsign's sign
  request, whose mu the KMS signs, and attaches only a signature that
  verifies against the object.

  @rule:publet-core.sig.mldsa
  Rule: An ML-DSA-87 signature verifies for the purpose it was made for and not for another

    Scenario: An ML-DSA-87 signature verifies for its purpose
      Given a well-formed object
      And an ML-DSA-87 key
      When I sign it with that key for purpose "endorse" and verify it for purpose "endorse"
      Then the verification succeeds
      And Python's ML-DSA-87 verifies the signature over the signed message

    Scenario: An ML-DSA-87 signature does not verify for another purpose
      Given a well-formed object
      And an ML-DSA-87 key
      When I sign it with that key for purpose "endorse" and verify it for purpose "retract"
      Then the verification fails

  @rule:pub-sign.legacy
  Rule: Ed25519 makes keys and signatures only when asked for as legacy

    Scenario: ML-DSA-87 is the default; Ed25519 is made only when asked for as legacy
      Given a well-formed object
      When I generate a key with "--alg=ed25519"
      Then it fails
      And stderr mentions "needs --legacy"

    Scenario: A legacy Ed25519 key signs nothing without --legacy
      Given a well-formed object
      And a legacy Ed25519 key
      When I sign it with that key with "--alg=ed25519" alone
      Then it fails
      And stderr mentions "needs --legacy"

    Scenario: A legacy Ed25519 signature is made with --legacy, and verifies
      Given a well-formed object
      And a legacy Ed25519 key
      When I sign it with that key with --legacy for purpose "endorse" and verify it as ed25519
      Then the verification succeeds

  @rule:publet-core.sig.elsewhere
  Rule: A key held elsewhere signs through a request, which takes only its signature of that object for that purpose

    Scenario: A prepared request is pubsign's, for the object's sha2-384 CID
      Given a well-formed object
      And an ML-DSA-87 key held elsewhere as "projects/p/locations/europe-north1/keyRings/release-keys/cryptoKeys/release-pubsign-schryer/cryptoKeyVersions/1"
      When I prepare a request for it with purpose "release"
      Then the request has exactly the fields version, message_id, purpose, key_ref, algorithm, public_key and mu
      And its message_id is the sha2-384 CID this suite computed for the object
      And its mu is the external mu this suite computed for the signed message

    Scenario: A signature over the object attaches to its request
      Given a well-formed object
      And an ML-DSA-87 key held elsewhere as "kms-key"
      And a request prepared for it with purpose "release"
      When I attach the key's signature of the object for purpose "release"
      Then the signature is attached

    Scenario: A signature over another object is not attached
      Given a well-formed object
      And an ML-DSA-87 key held elsewhere as "kms-key"
      And a request prepared for it with purpose "release"
      When I attach the key's signature of another object for purpose "release"
      Then nothing is attached

    Scenario: A signature for another purpose is not attached
      Given a well-formed object
      And an ML-DSA-87 key held elsewhere as "kms-key"
      And a request prepared for it with purpose "release"
      When I attach the key's signature of the object for purpose "endorse"
      Then nothing is attached
