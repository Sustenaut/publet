Feature: publet-core answers as the proved specification does
  The proofs are about the specification in Publet/, not about the Rust. So
  both are asked the same questions, and must give the same answers.

  Scenario: publet-core reads the integers the specification reads, and refuses the rest
    When both are asked to decode every integer of one or two bytes, every sixteen-bit one, and samples and near misses of the longer ones
    Then they give the same answers
    And some were accepted and some refused

  Scenario: publet-core writes each head as the specification writes it
    When both are asked for the head of every major type at each width and either side of it
    Then they give the same answers

  Scenario: publet-core signs the message the specification says
    When both are asked for the signed message of purposes and targets, with and without zero bytes
    Then they give the same answers
    And some were accepted and some refused
