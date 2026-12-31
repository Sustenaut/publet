@conformance @must-14.1.1
Feature: A replica checks who signed the records of a domain
  A client synchronizing by delta checks each record's signature before it
  stores anything. The signatures, and the keys that made them, travel with
  the records.

  @rule:pub-sync.signed-records
  Rule: A replica takes in what the domain's manifest covers, and after that only what its publisher signed

    Scenario: Records signed by the publisher are taken in
      Given a node serving a domain of five objects whose records are signed
      When a client synchronizes
      Then it succeeds
      And stderr does not mention "warning"
      And the replica holds 17 objects

    Scenario: Records that the manifest covers are taken in unsigned, with a warning
      Given a node serving a domain of five objects whose records are signed by nobody, and covered by its manifest
      When a client synchronizes
      Then it succeeds
      And stderr mentions "is unsigned; accepted"
      And the replica holds 11 objects

    Scenario: A record after those that nobody signed is refused
      Given a node serving a domain of five objects whose records are signed by nobody
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "generation 1"
      And stderr mentions "is after those the domain's manifest covers"

    Scenario: The publisher's signature covers the unsigned records before it
      Given a node serving a domain of five objects whose records are signed from the third on
      When a client synchronizes
      Then it succeeds
      And stderr mentions "generation 1"
      And the replica holds 15 objects

    Scenario: Records signed by another key from the third on are refused
      Given a node serving a domain of five objects whose records are forged from the third
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "generation 2"

    Scenario Outline: A history that no key but another's signed is refused
      Given a node serving a domain of five objects whose records are <how>
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "the author of the domain's manifest"

      Examples:
        | how                                                            |
        | all signed by another key than its manifest's                  |
        | all signed by a key that only says it rotates the publisher's  |
        | signed by nobody but a stranger, who signs the last            |
        | signed from the third by a key its manifest does not name      |

    Scenario: Another key that takes over is refused
      Given a node serving a domain of five objects whose records are signed from the third by another key
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "does not continue"

    Scenario Outline: A key that the publisher's was rotated to is the publisher's
      Given a node serving a domain of five objects whose records are <how>
      When a client synchronizes
      Then it succeeds
      And stderr does not mention "warning"
      And the replica holds <count> objects

      Examples:
        | how                                                         | count |
        | signed from the third by a key that rotates the publisher's | 20    |
        | all signed by a key that rotates the publisher's            | 20    |
        | signed from the third by a key linked to the publisher's    | 21    |

    Scenario Outline: A key link that one of its two keys did not sign links nothing
      Given a node serving a domain of five objects whose records are <how>
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "does not continue"

      Examples:
        | how                                                                           |
        | signed from the third by a key linked to the publisher's by the publisher alone |
        | signed from the third by a key linked to the publisher's by itself alone        |
