@porcelain
Feature: Make a signed record public, one record at a time
  A project keeps what it signs in a private storage tenant and what it
  publishes in a public one. A record is published once every record it
  links to directly is published; nothing is published as a side effect of
  publishing something else. `pub make-public RECORD` writes a signed
  `published` annotation, adds the record to the project's list and carries
  what goes public in the checkout. `pub make-public --verify` is what CI
  runs on that pull request, and the copy runs again: it reads the
  checkout alone.

  Background:
    Given a project whose publishing block lists the publisher "steward"
    And the author "reader" has signed the definition "A"
    And the author "reader" has signed the claim "B" depending on "A"

  @rule:publet-cli.make_public.links-first
  Rule: A record is published only once every record it links to is public

    Scenario: A record with an unpublished link stops, names it, and writes nothing
      When I make "B" public with "--yes"
      Then the exit code is 1
      And it prints "NOT PUBLISHED"
      And stderr mentions the identifier of "A"
      And stderr mentions "nothing is published as a side effect"
      And no list was written

    Scenario: Publishing goes from the bottom up: each published record unblocks the ones that link to it
      Given "A" is made public
      When I make "B" public with "--yes"
      Then it succeeds
      And the list publishes "A" then "B"
      When I verify the list
      Then it succeeds

    Scenario: A retracts relation on a published record is published like any other record
      Given "A" is made public
      And "B" is made public
      And the author "reader" has signed a "retracts" relation "R" from "B" to "A"
      When I make "R" public with "--yes"
      Then it succeeds
      And the list publishes "A" then "B" then "R"
      When I verify the list
      Then it succeeds

    Scenario: A link public in another corpus counts as published
      Given the project names another corpus whose public objects hold "A"
      When I make "B" public with "--yes"
      Then it succeeds
      And it prints "public at https://storage.example.test/other"

    Scenario: A list that publishes a record before one it links to fails the check
      Given "A" is made public
      And "B" is made public
      And the list's two entries are swapped
      When I verify the list
      Then it fails
      And it prints "which the list publishes after it"

    Scenario: A claim whose data is a blob waits for the blob to be published
      Given the project holds the PDF "P" in its blobs directory
      And the author "reader" has signed the claim "D" whose data is "P"
      When I make "D" public with "--yes"
      Then the exit code is 1
      And stderr mentions the identifier of "P"
      When I make "P" public with "--yes"
      And I make "D" public with "--yes"
      Then it succeeds
      And the list publishes "P" then "D"

    Scenario: A claim citing another claim as evidence waits for it to be published
      Given the author "reader" has signed the claim "E" citing "A" as evidence
      When I make "E" public with "--yes"
      Then the exit code is 1
      And stderr mentions the identifier of "A"
      Given "A" is made public
      When I make "E" public with "--yes"
      Then it succeeds

  @rule:publet-cli.make_public.publisher
  Rule: Only a publisher the project lists publishes a record, by signing that it is published

    Scenario: A record that links to nothing is published, and the list checks
      When I make "A" public with "--yes"
      Then it succeeds
      And it prints "published  "
      And the list publishes "A", flagged by a published annotation of "A" signed by "steward"
      And the checkout carries "A", its signature, its author's key and its published annotation
      When I verify the list
      Then it succeeds
      And it prints "1 record(s) listed; 0 problem(s); 0 link(s) to look up"

    Scenario: Only a publisher the project lists may sign a published record
      Given the secret at hand is the key "stranger"'s
      When I make "A" public with "--yes"
      Then the exit code is 77
      And stderr mentions "only a listed publisher may sign"
      And no list was written

    Scenario: A published annotation signed by a key the project does not list fails the check
      Given "A" is made public
      And the project no longer lists "steward" but "stranger"
      When I verify the list
      Then it fails
      And it prints "who is not a listed publisher"

    Scenario: A listed publisher whose key a KMS holds signs through PUB_SIGNER
      Given the project lists the publisher "release", whose key a KMS holds, and PUB_SIGNER has it sign
      When I make "A" public with "--yes"
      Then it succeeds
      And the published annotation carries a signature by "release" that verifies here

    Scenario: A KMS key that is not a listed publisher is refused, before anything is signed
      Given the workspace's key is a KMS key the project does not list, and PUB_SIGNER has it sign
      When I make "A" public with "--yes"
      Then the exit code is 77
      And stderr mentions "only a listed publisher may sign"
      And no list was written

  @rule:publet-cli.make_public.consent
  Rule: Nothing is published without a yes, and a dry run writes nothing

    Scenario: Without a terminal and without --yes, nothing is published
      When I make "A" public with "--no-input"
      Then the exit code is 77
      And stderr mentions "publishing needs a yes"
      And no list was written

    Scenario: A dry run shows what would become public and writes nothing
      When I make "A" public with "--dry-run"
      Then it succeeds
      And it prints "This becomes public in example-public"
      And it prints "dry run: nothing written"
      And no list was written

  @rule:publet-cli.make_public.author-signed
  Rule: A record its author has not signed is not published

    Scenario: A record its author has not signed is not published
      Given the author "reader" has written the definition "U" without signing it
      When I make "U" public with "--yes"
      Then the exit code is 1
      And stderr mentions "has no signature by its author"
      And no list was written

  @rule:publet-cli.make_public.check
  Rule: The check refuses a carried file that does not hash to its name, and a record listed twice

    Scenario: A carried file that does not hash to its name fails the check
      Given "A" is made public
      And the carried copy of "A" is altered
      When I verify the list
      Then it fails
      And it prints "does not hash to its name"

    Scenario: A record listed twice fails the check
      Given "A" is made public
      And the list's entry is repeated
      When I verify the list
      Then it fails
      And it prints "listed twice"

  @rule:publet-cli.make_public.look-up
  Rule: A link the list does not settle is named for the caller to look up

    Scenario: A link the list does not settle is handed to the caller to look up in the public tenants
      Given the project names another corpus whose public objects hold "A"
      And "B" is made public
      When I verify the list as JSON
      Then it succeeds
      And the lookups name "A", needed by "B", in "example-public" and in "https://storage.example.test/other"

    Scenario: The check names, in text, each link it hands to the caller
      Given the project names another corpus whose public objects hold "A"
      And "B" is made public
      When I verify the list
      Then it succeeds
      And it prints "look up  "
      And it prints "not on the list"

  @rule:publet-cli.make_public.blob
  Rule: A blob is published under its own identifier, and a claim whose medium is a blob is published without it

    Scenario: A blob is published as content under its identifier's name, with its type's extension
      Given the project holds the PDF "P" in its blobs directory
      When I make "P" public with "--yes"
      Then it succeeds
      And the list publishes "P" as content named from its identifier with ".pdf"
      And the checkout does not carry "P"

    Scenario: A claim whose medium is a blob is published without it, as the paper may stay private
      Given the project holds the PDF "P" in its blobs directory
      And the author "reader" has signed the claim "M" whose medium is "P"
      When I make "M" public with "--yes"
      Then it succeeds
      And the list publishes "M", flagged by a published annotation of "M" signed by "steward"
      And the checkout does not carry "P"

  @rule:publet-cli.make_public.refused
  Rule: A malformed command line, a publishing block that is missing or cannot be read, and a record not held are refused, each with its own exit code

    Scenario Outline: A command line pub cannot act on is refused with 2, saying why: <said>
      When I run make-public with <args>
      Then the exit code is 2
      And stderr mentions "<said>"

      Examples:
        | args                     | said                                           |
        | nothing                  | name a RECORD to publish, or --verify the list |
        | "--frobnicate"           | unknown option --frobnicate                    |
        | "A" "B"                  | is a second                                    |
        | "--verify" "--yes"       | --verify only reads                            |
        | "A" "--key-file"         | --key-file needs a FILE                        |

    Scenario: A project without a publishing block is told what is missing
      Given the project's pubrules.json has no publishing block
      When I make "A" public with "--yes"
      Then the exit code is 78
      And stderr mentions "has no `publishing` block"

    Scenario Outline: A publishing block pub cannot read is refused with 78, saying why: <said>
      Given the publishing block's "<key>" is <value>
      When I make "A" public with "--yes"
      Then the exit code is 78
      And stderr mentions "<said>"
      And no list was written

      Examples:
        | key        | value                                                                            | said                                                   |
        | version    | 2                                                                                | version must be 1                                      |
        | publishers | []                                                                               | publishers must list the key objects                   |
        | publishers | ["reader.david"]                                                                 | is not an identifier                                   |
        | tenants    | [{"name": "a", "private": true}, {"name": "b", "private": true}]                 | exactly one private tenant and one public one          |
        | tenants    | ["a", "b"]                                                                       | each tenant is                                         |
        | elsewhere  | [{"url": "http://x.example", "objects": "o"}]                                    | each of elsewhere is                                   |

    Scenario: A record named that the project does not hold is not found
      When I make an unknown identifier public with "--yes"
      Then the exit code is 66
