@porcelain
Feature: pub dates what it makes when it makes it
  `created` is the author's claim of when it wrote an object (Section 4.3).
  A key `pub sign --generate-key` makes, a signature `pub sign`, `pub build`
  or `pub publish` makes, and an object `pub compose`, `annotate`, `relate`,
  `revise`, `document`, `policy` or `domain` authors, is dated now, to the
  second, in UTC. --created dates one otherwise, and $PUB_CREATED pins
  every one, for tests and reproducible runs.

  Background:
    Given a workspace to sign in

  @rule:publet-cli.sign.dated
  Rule: What `pub` makes is dated now, unless `$PUB_CREATED` pins the date, and `--created` on a key goes before both

    Scenario: Unpinned, a new key is dated now
      Given pub's dates are not pinned
      When I make a key
      Then it succeeds
      And the key is dated within a minute of now

    Scenario: $PUB_CREATED pins a new key's date
      Given pub's dates are pinned to "2030-01-02T03:04:05Z"
      When I make a key
      Then it succeeds
      And the key is dated "2030-01-02T03:04:05Z"

    Scenario: --created dates a key, whatever $PUB_CREATED says
      Given pub's dates are pinned to "2030-01-02T03:04:05Z"
      When I make a key with "--created=2031-05-06T07:08:09Z"
      Then it succeeds
      And the key is dated "2031-05-06T07:08:09Z"

    Scenario: Unpinned, a signature is dated now
      Given pub's dates are not pinned
      And a key and an object to sign
      When I sign the object
      Then it succeeds
      And the signature is dated within a minute of now

    Scenario Outline: Unpinned, pub <command> dates what it authors now
      Given pub's dates are not pinned
      And a key and an object to sign
      When I author an object with pub <command>
      Then it succeeds
      And the authored object is dated within a minute of now

      Examples:
        | command  |
        | compose  |
        | annotate |
        | relate   |
        | revise   |
        | document |
        | policy   |
        | domain   |

    Scenario Outline: $PUB_CREATED pins what pub <command> authors
      Given a key and an object to sign
      And pub's dates are pinned to "2030-01-02T03:04:05Z"
      When I author an object with pub <command>
      Then it succeeds
      And the authored object is dated "2030-01-02T03:04:05Z"

      Examples:
        | command  |
        | compose  |
        | annotate |
        | relate   |
        | revise   |
        | document |
        | policy   |
        | domain   |
