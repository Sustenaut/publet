@conformance @must-10.3
Feature: Personhood bounds keys per person and decides nothing else
  It proves a human-issued credential underlies a key without revealing
  which human. It does not prove a human signed, and uniqueness is not
  honesty: the documented failures of modern science were committed by
  identified, credentialed, unique people.

  Scenario: Publishing never requires it
    Given a workspace
    When I compose a claim
    Then it succeeds
    And no personhood attestation was required

  @rule:publet-graph.personhood.two-schemes
  Rule: A verifier carries at least two schemes, each declaring its own anonymity

    Scenario: One scheme is not enough
      Given the program under test is "pub-person"
      When I run "pub-person --scheme=demo-unlinkable --schemes"
      Then it fails
      And stderr mentions "at least"

    Scenario: Two schemes declaring different anonymity are both carried
      Given the program under test is "pub-person"
      When I run "pub-person --scheme=demo-unlinkable --scheme=demo-issuer-linkable --schemes"
      Then it succeeds
      And their declared anonymity differs

  @rule:publet-graph.personhood.one-key
  Rule: A person holds one key in a scope, and may hold another in a different scope

    Scenario: A person holds one key per scope
      Given a verified personhood attestation in a scope
      When a second key presents the same nullifier in that scope
      Then it fails
      And stderr mentions "already holds a key"

    Scenario: The same person is unlinkable across scopes
      Given a verified personhood attestation in a scope
      When the same person presents in a different scope
      Then it is accepted
