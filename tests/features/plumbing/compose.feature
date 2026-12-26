@plumbing
Feature: Plumbing commands compose over CID lines
  The composition contract is behaviour, not convention, so it is tested.

  Background:
    Given a store containing the Appendix A fixture

  @rule:pub-lint.lines
  Rule: `pub-lint` reads the identifiers another program lists, and prints one JSON object a line

    Scenario: Listing by class feeds the lint command
      When I run the pipeline "pub-ls --class=empirical | pub-lint"
      Then every line of stdout is a JSON object with a "cid" field

  @rule:pub-edges.stdin
  Rule: `pub-edges` reads identifiers from stdin

    Scenario: Edges read CIDs from stdin
      When I pipe P1 into "pub-edges --kind=supersedes --in"
      Then stdout lists P4

  @rule:pub-ls.type
  Rule: `pub-ls` lists only the objects of the type asked for

    Scenario: Filtering by type yields only that type
      Given the program under test is "pub-ls"
      When I run "pub-ls --dir=. --type=claim.relation"
      Then every line of stdout is a CID
      And each names an object of type "claim.relation"
