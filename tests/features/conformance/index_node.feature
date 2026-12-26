@conformance @must-13.3
Feature: An index publishes what its ranking rests on
  Requiring an operator to run particular code, or to price at cost, is not
  checkable from outside. Recomputation is checkable by everyone, so every
  result carries the policy and the snapshot it was computed over.

  @rule:pub-index.viewpoint
  Rule: A ranking names the policy and the snapshot it rests on, and is made under no policy unless one is named

    Scenario: A caller must name the viewpoint
      Given a store containing the Appendix A fixture
      When I run the index without naming a policy
      Then it fails
      And stderr mentions "viewpoint"

    Scenario: Every result names its policy and snapshot
      Given a store with a policy
      When I run the index under that policy
      Then every result names the policy
      And every result names the snapshot

  @rule:pub-index.reproducible
  Rule: The same policy over the same store ranks the same each time

    Scenario: The ranking is reproducible
      Given a store with a policy
      When I run the index under that policy twice
      Then both runs produce identical output
