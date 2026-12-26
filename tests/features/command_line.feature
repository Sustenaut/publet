Feature: Every program follows the pub* command-line rules
  The 26 plumbing programs and pub share one command line (publet-args),
  by the rules in Sustenaut/pubcli's RULES.md: help on stdout, one-line
  versions, a machine-readable description, and exit 2 for a bad command
  line, with nothing on stdout. `pubcli check` verifies the same from
  outside once publet's pubrules.json declares its programs.

  @rule:publet-args.help
  Rule: A program, and a command of `pub`, prints its help on stdout and exits 0

    Scenario Outline: <program> prints its help on stdout and exits 0
      Given the program under test is "<program>"
      When I run "<program> --help"
      Then it succeeds
      And it prints a line matching "Usage:"
      When I run "<program> -h"
      Then it succeeds

      Examples:
        | program        |
        | pub-ann        |
        | pub-canon      |
        | pub-cat        |
        | pub-cid        |
        | pub-cite       |
        | pub-closure    |
        | pub-code-tree  |
        | pub-delta      |
        | pub-divergence |
        | pub-edges      |
        | pub-eval       |
        | pub-index      |
        | pub-lineage    |
        | pub-lint       |
        | pub-ls         |
        | pub-merkle     |
        | pub-migrate    |
        | pub-person     |
        | pub-proof      |
        | pub-serve      |
        | pub-settle     |
        | pub-sign       |
        | pub-store      |
        | pub-sync       |
        | pub-term       |
        | pub-verify     |
        | pub            |

    Scenario: pub prints a command's help on stdout and exits 0
      Given the program under test is "pub"
      When I run "pub read --help"
      Then it succeeds
      And it prints a line matching "Usage:"
      And it prints a line matching "  pub read *"

  @rule:publet-args.version
  Rule: A program prints its name and version on one line

    Scenario Outline: <program> prints its name and version on one line
      Given the program under test is "<program>"
      When I run "<program> --version"
      Then it succeeds
      And it prints a line matching "<program> *"
      When I run "<program> -V"
      Then it succeeds

      Examples:
        | program        |
        | pub-ann        |
        | pub-canon      |
        | pub-cat        |
        | pub-cid        |
        | pub-cite       |
        | pub-closure    |
        | pub-code-tree  |
        | pub-delta      |
        | pub-divergence |
        | pub-edges      |
        | pub-eval       |
        | pub-index      |
        | pub-lineage    |
        | pub-lint       |
        | pub-ls         |
        | pub-merkle     |
        | pub-migrate    |
        | pub-person     |
        | pub-proof      |
        | pub-serve      |
        | pub-settle     |
        | pub-sign       |
        | pub-store      |
        | pub-sync       |
        | pub-term       |
        | pub-verify     |
        | pub            |

  @rule:publet-args.describe
  Rule: A program describes its command line as JSON

    Scenario Outline: <program> describes itself as pubcli.describe/1
      Given the program under test is "<program>"
      When I run "<program> --describe"
      Then it succeeds
      And the JSON it prints has "program" equal to "<program>"
      And the JSON it prints has "schema" equal to "pubcli.describe/1"

      Examples:
        | program        |
        | pub-ann        |
        | pub-canon      |
        | pub-cat        |
        | pub-cid        |
        | pub-cite       |
        | pub-closure    |
        | pub-code-tree  |
        | pub-delta      |
        | pub-divergence |
        | pub-edges      |
        | pub-eval       |
        | pub-index      |
        | pub-lineage    |
        | pub-lint       |
        | pub-ls         |
        | pub-merkle     |
        | pub-migrate    |
        | pub-person     |
        | pub-proof      |
        | pub-serve      |
        | pub-settle     |
        | pub-sign       |
        | pub-store      |
        | pub-sync       |
        | pub-term       |
        | pub-verify     |
        | pub            |

  @rule:publet-args.unknown
  Rule: An unknown option, an abbreviation or an unknown command exits 2

    Scenario Outline: <program> refuses an unknown option, and an abbreviation, with exit 2
      Given the program under test is "<program>"
      When I run "<program> --zz-no-such-option"
      Then the exit code is 2
      And stdout is empty
      And stderr mentions "<program>: unknown option --zz-no-such-option"
      When I run "<program> --versio"
      Then the exit code is 2
      And stderr mentions "did you mean --version?"

      Examples:
        | program        |
        | pub-ann        |
        | pub-canon      |
        | pub-cat        |
        | pub-cid        |
        | pub-cite       |
        | pub-closure    |
        | pub-code-tree  |
        | pub-delta      |
        | pub-divergence |
        | pub-edges      |
        | pub-eval       |
        | pub-index      |
        | pub-lineage    |
        | pub-lint       |
        | pub-ls         |
        | pub-merkle     |
        | pub-migrate    |
        | pub-person     |
        | pub-proof      |
        | pub-serve      |
        | pub-settle     |
        | pub-sign       |
        | pub-store      |
        | pub-sync       |
        | pub-term       |
        | pub-verify     |
        | pub            |

    Scenario: pub suggests the command meant, and exits 2
      Given a scratch directory
      And the program under test is "pub"
      When I run "pub raed"
      Then the exit code is 2
      And stdout is empty
      And stderr mentions "pub: unknown command 'raed'"
      And stderr mentions "did you mean 'read'?"

  @rule:pub-closure.not-held
  Rule: An object that is not in the corpus exits 66

    Scenario: An object that is not in the corpus exits 66
      Given the program under test is "pub-closure"
      When I run "pub-closure --dir . pub:sha2-256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
      Then the exit code is 66
