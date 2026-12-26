@conformance @must-14.3.1 @must-14.4
Feature: A replica need not trust the peer it synchronizes from
  A reader that asks a node can ask another. One that holds a replica has no
  second opinion, so what a peer leaves out of a synchronization stays out,
  unseen. A client therefore replays the domain's records, compares every
  membership root, and stores nothing until every member is there.

  @rule:publet-net.sync.whole-domain
  Rule: A client stores what a peer sends only when it is the domain asked for, whole and with nothing else

    Scenario Outline: A whole domain is taken in
      Given a node serving a domain of five objects
      When a client synchronizes with "<command>"
      Then the replica holds every member of the domain

      Examples:
        | command  |
        | pub-sync |
        | pub sync |

    Scenario: A replica that lacks the genesis takes in the whole domain
      Given a node serving a domain of five objects
      And a replica that holds all of it but the genesis and its member
      When a client synchronizes
      Then the replica holds every member of the domain
      And the replica holds the genesis

    Scenario Outline: A peer that sends anything else is refused
      Given a node serving a domain of five objects
      And the node sends <what>
      When a client synchronizes with "<command>"
      Then it is refused, and nothing is stored
      And stderr mentions "<reason>"

      Examples:
        | command  | what                                      | reason                                  |
        | pub-sync | all but one member                        | 1 member(s) of the domain were left out |
        | pub sync | all but one member                        | 1 member(s) of the domain were left out |
        | pub-sync | an object no record adds                  | is not in the domain                    |
        | pub sync | an object no record adds                  | is not in the domain                    |
        | pub-sync | a record that declares another membership | yields membership root                  |
        | pub sync | a record that declares another membership | yields membership root                  |
        | pub-sync | all but one record                        | expected index 2, found 3               |
        | pub-sync | two records of one generation             | another record of generation 4          |
        | pub-sync | no manifest                               | manifest was not sent                   |
        | pub-sync | a history of other objects                | no generation reaches                   |

    Scenario: A peer that has not reached the generation asked for is refused
      Given a node serving a domain of five objects
      When a client synchronizes to generation 9
      Then it is refused, and nothing is stored
      And stderr mentions "generation 9 was asked for, and the history ends at 4"

  @rule:publet-net.sync.what-came-after
  Rule: A replica that holds a domain asks only for what came after, however far behind it is

    Scenario: A replica far behind catches up in two requests
      Given a node serving a domain of one object that a replica holds
      And the domain gained 20 generations since
      When a client synchronizes
      Then the replica holds every member of the domain
      And the node was asked for its checkpoints and one delta, and nothing else

  @rule:publet-net.sync.one-history
  Rule: A replica takes in only a history that continues the one it holds

    Scenario: A peer that shows another history is refused
      Given a node serving a domain of one object that a replica holds
      And the node now serves a generation that follows another history
      When a client synchronizes
      Then it fails
      And stderr mentions "does not follow the record before it"
      And the replica holds what it held before
