@conformance @must-14.1.1
Feature: A replica checks who signed the records of a domain
  A client synchronizing by delta checks each record's signature before it
  stores anything. The signatures, and the keys that made them, travel with
  the records.

  @rule:pub-sync.signed-records
  Rule: A replica refuses a history that another key than the publisher's signed from its genesis, and warns of unsigned records and of another key after them

    Scenario: Records signed by the publisher are taken in
      Given a node serving a domain of five objects whose records are signed
      When a client synchronizes
      Then it succeeds
      And stderr does not mention "warning"
      And the replica holds 17 objects

    Scenario: Records that nobody signed are taken in with a warning
      Given a node serving a domain of five objects
      When a client synchronizes
      Then it succeeds
      And stderr mentions "is unsigned; accepted"
      And the replica holds 11 objects

    Scenario: Records signed by another key from the third on are refused
      Given a node serving a domain of five objects whose records are forged from the third
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "generation 2"

    Scenario Outline: A whole history that another key signed is refused
      Given a node serving a domain of five objects whose records are <how>
      When a client synchronizes
      Then it is refused, and nothing is stored
      And stderr mentions "the author of the domain's manifest"

      Examples:
        | how                                                            |
        | all signed by another key than its manifest's                  |
        | all signed by a key that only says it rotates the publisher's  |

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

    Scenario: A publisher that had no key at first is taken in with a warning
      Given a node serving a domain of five objects whose records are signed from the third, the first by nobody
      When a client synchronizes
      Then it succeeds
      And stderr mentions "generation 1"
      And stderr mentions "nothing shows that this key continues"
