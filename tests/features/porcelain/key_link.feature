@porcelain @must-10.5
Feature: A key link makes a KMS key made on its own continue a corpus's key
  A release corpus's KMS key was registered on its own, with no `rotates`,
  and signed generations before anything named it a successor: a reader
  then finds a generation signed by a key that does not continue the one
  before it, and refuses the corpus as a parent. `pub key link` repairs
  that without changing a signed object: a `key-link` object, authored by
  the KMS key, names the earlier key and the KMS key, and both sign it for
  "rotation". The KMS here is a stand-in: Python's cryptography holds an
  ML-DSA-87 key and signs the mu each request carries.

  @rule:publet-cli.sign.key-link
  Rule: A key link both keys signed makes the KMS key continue the earlier one, and with either signature missing it links nothing

    Background:
      Given a corpus "demo" whose legacy Ed25519 key published the publet "tool.x"
      And a later generation of it signed through a KMS by a key object registered on its own

    Scenario: A parent whose KMS-signed generation breaks its chain is refused before the link
      Given a child corpus "proj" of the corpus
      When I ask the child's corpus status
      Then it fails
      And stderr mentions "does not continue"

    Scenario: A link both keys signed, and attested, repairs the parent
      Given the corpus links its key to the KMS key, the KMS signs the link, and the corpus attests
      And a child corpus "proj" of the corpus
      When I ask the child's corpus status
      Then it succeeds

    Scenario: The attestation covers the old key's signature of the link, so the parent reads after 2027-03-31 too
      Given the corpus links its key to the KMS key, the KMS signs the link, and the corpus attests
      And a child corpus "proj" of the corpus that trusts the KMS key
      When I ask the child's corpus status on 2027-04-01
      Then it succeeds

    Scenario Outline: A link missing either key's signature links nothing
      Given the corpus links its key to the KMS key, the KMS signs the link, and the corpus attests
      And a copy of the corpus without <whose> signature of the link
      And a child corpus "proj" of the copy
      When I ask the child's corpus status
      Then it fails
      And stderr mentions "does not continue"

      Examples:
        | whose          |
        | the old key's  |
        | the KMS key's  |

  @rule:publet-cli.sign.key-link-checks
  Rule: A link is made only to an ML-DSA-87 key object stating the KMS key's public key, with no rotates of its own

    Background:
      Given a corpus "demo" whose legacy Ed25519 key published the publet "tool.x"
      And a later generation of it signed through a KMS by a key object registered on its own

    Scenario: A KMS public key the key object does not state is refused, and nothing changes
      When I link the corpus's key to the KMS key object with another public key
      Then it fails
      And stderr mentions "states another public key"
      And the corpus's author is still its legacy key

  @rule:publet-cli.sign.key-link-from
  Rule: The key linked from may be a local ML-DSA-87 key, or a key already retired by a succession

    Scenario: A corpus whose own key is a local ML-DSA-87 key links it too
      Given a corpus "demo" whose local ML-DSA-87 key published the publet "tool.x"
      And a later generation of it signed through a KMS by a key object registered on its own
      And the corpus links its key to the KMS key, the KMS signs the link, and the corpus attests
      And a child corpus "proj" of the corpus
      When I ask the child's corpus status
      Then it succeeds

    Scenario: A corpus that already succeeded its key to the KMS links from the retired key
      Given a corpus "demo" whose legacy Ed25519 key published the publet "tool.x"
      And a later generation of it signed through a KMS by a key object registered on its own
      And the corpus succeeds its key to the KMS key, which signs the rotation
      And the corpus links its retired key to the KMS key, the KMS signs the link, and the corpus attests
      And a child corpus "proj" of the corpus
      When I ask the child's corpus status
      Then it succeeds

  @rule:publet-cli.attest.key-link-begun
  Rule: Only a link both keys signed counts: one begun and never finished neither links nor stands against one that was finished

    Background:
      Given a corpus "demo" whose legacy Ed25519 key published the publet "tool.x"
      And a later generation of it signed through a KMS by a key object registered on its own

    Scenario: Attesting with a link begun and never finished is refused
      Given the corpus begins a link of its key to the KMS key, which the KMS never signs
      When I attest the corpus
      Then it fails
      And stderr mentions "none is signed by both its keys"

    Scenario: A link begun from the corpus's key and then made again, finished, repairs the parent
      Given the corpus begins a link of its key to the KMS key, which the KMS never signs
      And the corpus links its retired key to the KMS key, the KMS signs the link, and the corpus attests
      And a child corpus "proj" of the corpus
      When I ask the child's corpus status
      Then it succeeds

    Scenario: A link begun from another key, then one from the corpus's key, finished, repairs the parent
      Given the corpus begins a link of another key of its own to the KMS key, which the KMS never signs
      And the corpus links its retired key to the KMS key, the KMS signs the link, and the corpus attests
      And a child corpus "proj" of the corpus
      When I ask the child's corpus status
      Then it succeeds
