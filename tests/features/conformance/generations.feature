@conformance @must-14.1.1
Feature: A generation declares its membership change
  Leaving a removal to be discovered reveals it only to a reader who thinks
  to look. Requiring the publisher to declare it, with a justification, as a
  condition of the generation parsing is the difference between auditable
  and audited.

  @rule:publet-domain.generation.removal-accounted
  Rule: A generation that removes a member refers to what accounts for it

    Scenario: A removal without a justification is refused
      Given a generation removing a member with no accounting reference
      When I read the generation
      Then it fails
      And stderr mentions "no `ref` accounting for it"

    Scenario: A removal with a justification is well formed
      Given a generation removing a member with a tombstone reference
      When I read the generation
      Then stderr does not mention "no `ref` accounting"
      And stderr does not mention "unknown cause"

  @rule:publet-domain.delta.undeclared-removal
  Rule: A generation that loses a member without declaring it is refused

    Scenario: An undeclared removal makes the generation malformed
      Given a membership that loses a member
      And a generation record declaring no removals
      When the delta is applied to the membership before the loss
      Then it fails
      And stderr mentions "membership root"
