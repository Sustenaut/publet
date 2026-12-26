@conformance @must-11.1 @must-11.8
Feature: Standing is relative to a declared viewpoint
  There is no network-wide standing. Two readers with different trust roots
  compute different results from identical data, and both are correct.

  @rule:publet-eval.standing.viewpoint
  Rule: One claim may have different outcomes under different policies

    Scenario: A claim's outcome depends on the policy evaluating it
      Given the "02-unreplicated" vector
      And the same vector evaluated under a policy with a replication floor of zero
      When I evaluate it under each policy
      Then the result's "as given" is "unreplicated"
      And the result's "with a floor of zero" is "accepted"

  @rule:publet-eval.policy.roots
  Rule: A policy names at least one root

    Scenario: A policy with no roots is refused
      Given an evaluation vector whose policy declares no roots
      When I evaluate it
      Then it fails
      And stderr mentions "at least one root"

  @rule:publet-eval.policy.iterations
  Rule: A policy that asks for more iterations than the limit is refused

    @must-16
    Scenario: An unbounded iteration count is refused
      Given an evaluation vector whose policy asks for 5000 iterations
      When I evaluate it
      Then it fails
      And stderr mentions "exceeds the limit"
