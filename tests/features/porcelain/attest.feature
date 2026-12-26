@porcelain @must-15
Feature: A corpus attests its legacy objects, and a reader decides whom to trust
  An Ed25519 signature is legacy (Section 18.8): it counts only when a
  current signature attests it. `pub corpus attest` lists every legacy
  object of a corpus -- each named by sha2-256, and each Ed25519 signature
  -- with the sha2-384 digest of its bytes, in numbered chunks one
  ML-DSA-87 signature over an index seals. Which attesters count is the
  reader's own setting, `attest-trust`, never the corpus's. A reader that
  names none still counts legacy signatures, and says they are not yet
  attested.

  Background:
    Given a corpus "demo" whose legacy Ed25519 key published the publet "tool.x"

  @rule:publet-cli.corpus.legacy-parent
  Rule: A child that names no attester counts its parent's legacy records through 2027-03-31, and one that trusts an attester counts only what that attester attested

    Scenario: A child that names no attester stops counting its parent's legacy records after 2027-03-31
      Given a child corpus "proj" of the corpus
      When I ask the child's corpus status on 2027-03-31
      Then it succeeds
      When I ask the child's corpus status on 2027-04-01
      Then it fails
      And stderr mentions "signed only by a legacy Ed25519 key, which this reader no longer counts"
      And stderr mentions "names no attester"

    Scenario: A child that trusts its parent's attester counts the attested legacy records after 2027-03-31 too
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a child corpus "proj" of the corpus that trusts the corpus's new key
      When I ask the child's corpus status on 2027-03-31
      Then it succeeds
      When I ask the child's corpus status on 2027-04-01
      Then it succeeds

    Scenario: A child that trusts an attester counts no legacy record of its parent it has not attested
      Given the corpus moves to an ML-DSA-87 key
      And a child corpus "proj" of the corpus that trusts the corpus's new key
      When I ask the child's corpus status on 2027-03-31
      Then it fails
      And stderr mentions "no attestation by a key `attest-trust` names covers it"

  @rule:publet-cli.attest.cutoff
  Rule: A reader that names no attester counts a legacy signature through 2027-03-31, and says it is not yet attested

    Scenario: A legacy signature reads as not yet attested when the reader names no attester
      When I read the publet's claim in the corpus
      Then it prints "legacy (not yet attested)"
      And reading it as JSON gives the signature "legacy"

    Scenario: A reader that names no attester stops counting a legacy signature after 2027-03-31
      When I read the publet's claim in the corpus on 2027-03-31
      Then it prints "legacy (not yet attested)"
      When I read the publet's claim in the corpus on 2027-04-01
      Then it prints "no: a legacy signature no attestation this workspace trusts covers"

    Scenario: A directory read alone stops counting a legacy signature after 2027-03-31
      When I read the publet's claim from the corpus's objects directory on 2027-03-31
      Then it prints "legacy (not yet attested)"
      When I read the publet's claim from the corpus's objects directory on 2027-04-01
      Then it prints "no: a legacy signature no attestation this workspace trusts covers"

  @rule:publet-cli.attest.trusted
  Rule: A reader that trusts an attester counts a legacy signature only when that attester attested it, after 2027-03-31 too

    Scenario: An attested legacy signature counts after 2027-03-31 too
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a reader checkout of the corpus that trusts the corpus's new key
      When I read the publet's claim in the reader checkout on 2027-04-01
      Then it prints "yes, by its author"

    Scenario: An attested legacy signature counts for a reader that trusts the attester
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a reader checkout of the corpus that trusts the corpus's new key
      When I read the publet's claim in the reader checkout
      Then it prints "yes, by its author"
      And reading it as JSON in the reader checkout gives the signature "verified"

    Scenario: An attestation counts in a corpus that names itself otherwise
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a reader checkout of the corpus that trusts the corpus's new key
      And the reader checkout's corpus is renamed "child"
      When I read the publet's claim in the reader checkout
      Then reading it as JSON in the reader checkout gives the signature "verified"

    Scenario: A legacy signature counts for nothing when the trusted attester has not attested it
      Given the corpus moves to an ML-DSA-87 key
      And a reader checkout of the corpus that trusts the corpus's new key
      When I read the publet's claim in the reader checkout
      Then it prints "no: a legacy signature no attestation this workspace trusts covers"
      And reading it as JSON in the reader checkout gives the signature "unattested"

    Scenario: An attestation by a key the reader does not trust covers nothing
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a reader checkout of the corpus that trusts only another key
      When I read the publet's claim in the reader checkout
      Then reading it as JSON in the reader checkout gives the signature "unattested"

  @rule:publet-cli.attest.lineage
  Rule: A new key continues the lineage of an object that a legacy key signed, once that signature is attested

    Scenario: A trusting reader sees the new key continue the old key's work
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And the corpus trusts its new key to attest
      When the new key revises the old key's claim
      Then the bundle of the old claim shows the revision as its lineage's head

  @rule:publet-cli.attest.whole
  Rule: An attestation with a chunk missing covers nothing, and an altered chunk is refused

    Scenario: An attestation missing a chunk covers nothing
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a reader checkout of the corpus that trusts the corpus's new key, missing one chunk
      When I read the publet's claim in the reader checkout
      Then stderr mentions "covers nothing"
      And stderr mentions "is not held"
      And reading it as JSON in the reader checkout gives the signature "unattested"

    Scenario: A chunk altered after it was committed is refused by name
      Given the corpus moves to an ML-DSA-87 key and attests its objects
      And a reader checkout of the corpus whose first chunk was altered in place
      When I import the reader checkout's objects
      Then it fails
      And stderr mentions "does not hash to"

  @rule:publet-cli.attest.covers
  Rule: Attesting covers every legacy object the corpus commits, and makes no new generation

    Scenario: Attesting writes chunks and a signed index, and no new generation
      When the corpus moves to an ML-DSA-87 key and attests its objects
      Then the attestation's chunks cover every legacy object the corpus commits
      And the corpus's generation is as it was

  @rule:publet-cli.attest.kms
  Rule: A corpus whose key a KMS holds attests with a signature the KMS makes

    Scenario: A corpus whose key a KMS holds attests through a prepared request
      Given the corpus moves to an ML-DSA-87 key a KMS holds
      When I attest the corpus, the KMS signs the index's mu, and I attach it
      Then it succeeds
      And a reader checkout of the corpus that trusts the KMS key reads the claim as "verified"

  @rule:publet-cli.attest.current-key
  Rule: A corpus whose key is legacy cannot attest, and is told to move to a new key first

    Scenario: A corpus still on a legacy key is told to move first
      When I run pub corpus attest in the corpus
      Then it fails
      And stderr mentions "run `pub key succeed` first"
