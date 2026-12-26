@plumbing @must-11.4
Feature: The acceptance predicate reaches every outcome

  @rule:publet-eval.standing.outcomes
  Rule: Each committed vector has the outcome the specification gives it

    Scenario Outline: Each vector evaluates to its specified outcome
      Given the "<vector>" vector
      When I evaluate it
      Then it succeeds
      And the JSON it prints has "result" equal to "<outcome>"

      Examples:
        | vector          | outcome       |
        | 01-chain        | accepted      |
        | 02-unreplicated | unreplicated  |
        | 03-refuted      | rejected      |
        | 04-restricted   | unreplicated  |
        | 05-proof        | accepted      |
        | 06-contested    | contested     |
        | 08-normative    | not-truth-apt |
        | 10-retracted    | rejected      |

  @rule:publet-eval.standing.disputes
  Rule: A dispute raises the divergence factor only with weight behind it, so an unvouched one adds nothing

    Scenario: Unvouched disputes contribute nothing to the divergence factor
      Given the "07-dispute-spam" vector
      When I evaluate it
      Then the delta is "0.000000"
      And the JSON it prints has "result" equal to "accepted"

    Scenario: A weighted argued dispute raises the divergence factor
      Given the "06-contested" vector
      When I evaluate it
      Then the delta is greater than "0.000000"
