@plumbing @must-4.2
Feature: Content identifiers name bytes exactly

  @rule:publet-core.cid.hash-of-bytes
  Rule: An object's identifier is the hash of its bytes, by sha2-256 or by sha2-384

    Scenario: The identifier matches one computed independently
      Given a well-formed object
      When I run "pub-cid" with that object on stdin
      Then the exit code is 0
      And stdout is the CID this suite computed for the input

    Scenario: A sha2-384 identifier matches one computed independently
      Given a well-formed object
      When I run "pub-cid" with "--alg=sha2-384" and that object on stdin
      Then the exit code is 0
      And stdout is the sha2-384 CID this suite computed for the input

    Scenario: Identifiers are stable across runs
      Given a well-formed object
      When I run "pub-cid" with that object on stdin twice
      Then both runs produce identical output

    Scenario: A single changed byte changes the identifier
      Given a well-formed object
      And a second object differing only in its created field
      When I run "pub-cid" on each
      Then the two identifiers differ

  @rule:pub-cid.canonical-only
  Rule: Bytes that are not canonical are given no identifier

    Scenario Outline: Non-canonical bytes have no identifier
      Given an object encoded with <defect>
      When I run "pub-cid" with that object on stdin
      Then the exit code is 1
      And stdout is empty

      Examples:
        | defect                     |
        | a non-shortest integer     |
        | unsorted map keys          |
        | a duplicate map key        |
        | an indefinite-length array |
        | a float value              |
        | text in NFD                |
        | a non-text map key         |
        | invalid UTF-8              |
        | a CBOR tag                 |
        | trailing data              |
