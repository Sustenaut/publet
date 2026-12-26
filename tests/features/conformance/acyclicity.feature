@conformance @must-6
Feature: Acyclic relation kinds reject cycle-closing edges
  Relations may cycle in general; mutual dispute is ordinary disagreement.
  These three express a lineage or a presupposition, which a cycle would
  make incoherent.

  @rule:publet-graph.graph.acyclic
  Rule: A cycle of `supersedes`, `depends` or `derived-from` relations is refused; one of `disputes`, `supports` or `equivalent` is not

    Scenario Outline: A cycle in an acyclic kind is refused
      Given two publets A and B
      And a "<kind>" relation from A to B
      When a "<kind>" relation from B to A is added
      And I load the store
      Then it fails
      And stderr mentions "closes a cycle"

      Examples:
        | kind         |
        | supersedes   |
        | depends      |
        | derived-from |

    Scenario Outline: Cycles are permitted where the specification allows them
      Given two publets A and B
      And a "<kind>" relation from A to B
      When a "<kind>" relation from B to A is added
      And I load the store
      Then it succeeds

      Examples:
        | kind       |
        | disputes   |
        | supports   |
        | equivalent |
