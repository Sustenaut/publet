@conformance @must-7.2 @must-10.1
Feature: Only a human principal counts toward a replication floor
  Institutions are immortal and humans are not. Institutional resources are
  welcome; the person who ran the instrument signs, with the institution
  recorded as an affiliation.

  @rule:publet-cli.sign.principal
  Rule: A key is made only with one of the known principals

    Background:
      Given the program under test is "pub"

    Scenario: A key must declare what it is
      When I run "pub init"
      And I run "pub sign --generate-key"
      Then it fails
      And stderr mentions "--principal is required"

    Scenario: A key may not declare a principal nobody knows
      When I run "pub init"
      And I run "pub sign --generate-key --principal=robot"
      Then it fails
      And stderr mentions "unknown principal: robot"

    Scenario: A key that declares a known principal is made
      When I run "pub init"
      And I run "pub sign --generate-key --principal=human"
      Then it succeeds

  @rule:publet-eval.gather.independent-people
  Rule: Only reproductions by different people count toward the replication floor

    Scenario: Reproductions from a human principal count
      Given a claim with two reproductions from human principals
      When I ask why
      Then the independent consistent count is 2

    Scenario: One person reproducing twice is one reproduction
      Given a claim reproduced twice by one person
      When I ask why
      Then the independent consistent count is 1

    Scenario: Reproductions from an organization do not count toward the floor
      Given a claim with two reproductions from an organization
      When I ask why
      Then the independent consistent count is 0
      And it prints "result           unreplicated"
