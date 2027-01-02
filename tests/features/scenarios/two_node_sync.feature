@scenario @must-14.4
Feature: Two nodes reach the same state by delta

  @rule:publet-net.server.declared-set
  Rule: A node publishes which domains it serves

    Scenario: The declared set is published as domain identifiers
      Given a node serving a domain of five objects
      When the declared set is requested
      Then it names the served domain

  @rule:publet-net.server.objects-held
  Rule: A node serves each object it holds, and says not found of no other reason than not holding it

    Background:
      Given a node serving a domain of five objects

    Scenario: An object fetched over the wire verifies
      When the first member is fetched by identifier
      Then it verifies against the identifier requested

    Scenario: An object the node does not hold is reported as not found
      When an object that was never published is fetched
      Then the request fails with a not-found status

  @rule:publet-net.server.checkpoints
  Rule: A node offers checkpoints, so a client far behind need not walk every generation

    Scenario: Checkpoints are offered so a client far behind need not walk
      Given a node serving a domain of five objects
      When the checkpoints are requested
      Then they are exponentially spaced below the head

  @rule:publet-net.server.membership-proof @must-14.1.1
  Rule: A node proves whether an object is in a domain, so a client need not believe it

    Background:
      Given a node serving a domain of five objects

    Scenario Outline: The proof holds against the root the last record declares
      When a proof about <object> is requested
      Then it proves that the object is <finding>

      Examples:
        | object                          | finding |
        | the first member                | present |
        | the last member                 | present |
        | an object that no record adds   | absent  |

  @rule:pub-sync.whole-domain
  Rule: A replica that synchronizes a domain holds all of it, each object under the identifier it verifies against

    Scenario: A replica syncs and holds every object
      Given a node serving a domain of five objects
      When a client synchronizes
      Then the replica holds 17 objects
      And every stored object verifies against its identifier

  @rule:publet-net.sync.replica-serves
  Rule: A replica serves the domain it took in once it is declared, and not before

    Scenario: A second replica takes the domain in from the first
      Given a node serving a domain of five objects
      And a replica of it that is declared and served
      When a client synchronizes from the replica
      Then it succeeds
      And the replica holds 17 objects

    Scenario: A replica that is not declared serves no domain
      Given a node serving a domain of five objects
      And a replica of it that is served
      When a client synchronizes from the replica
      Then it fails
      And stderr mentions "peer returned 404"

    Scenario Outline: A replica that is not declared does not say that it holds the domain
      Given a node serving a domain of five objects
      And a replica of it that is served
      When the domain's <route> is requested
      Then the request fails with a not-found status

      Examples:
        | route        |
        | pack         |
        | generation/0 |
        | delta/0/0    |
        | delta/0/4    |
        | checkpoints  |

  @rule:pub-sync.max-pack
  Rule: A client takes no more in one answer than it was told to

    Scenario: A domain larger than the client takes is refused
      Given a node serving a domain of five objects
      When a client that takes 1000 bytes synchronizes
      Then it fails
      And stderr mentions "peer sent more than 1000 bytes"
      And the replica holds 0 objects
