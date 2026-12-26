@porcelain
Feature: Families are bundled for a theme, one bundle per family and per code
  `pub bundle` writes one bundle per family and a name bundle for each code it
  defines, pointing at the family and the code, so a page for a class needs
  nothing but its bundle. A generation record is signed as it is written.

  Background:
    Given a workspace

  @rule:publet-cli.bundle.family-codes
  Rule: A code that a family defines has a name bundle that points at the family and the code

    Scenario: A code's name bundle points at its family and the code
      When I compose a release
      And I write the family bundles
      Then it succeeds
      And the name "63" has a bundle pointing at the family under "6" and the code "63"
      And the name "62-1/-9" has a bundle pointing at the family under "6" and the code "62-1/-9"
      And the family under "6" has no name of its own

  @rule:publet-cli.bundle.family
  Rule: The bundles say how a family, its classes and what surrounds them relate: parent, edition, rival and member

    Scenario: A family's bundle lists its classes and the families around them
      When I compose a release
      And I write the family bundles
      Then the bundle of the family under "6" names its parent "6" and its grouping 2
      And the bundle of the family under "6" lists "63" as a member and "62-1/-9" as an auxiliary heading a family
      And the bundle of the family under "6" says the family under "----" is broader

    Scenario: An edition's bundle says what it lists, and each family says it is listed
      When I compose a release
      And I write the family bundles
      Then the edition's bundle is sorted "edition"
      And the family under "6" says it is listed in the edition

    Scenario: A rival for a code is shown on both sides
      When I compose a release
      And I compose a concept at "63"
      And I write the family bundles
      Then the name "63" lists the family and the concept
      And the bundle of the family under "6" shows the concept competing for "63"
      And the concept's bundle shows the family competing for its code

    Scenario: Something classified under a class is shown on the class
      When I compose the family under "6"
      And I classify a claim under the family with aspect "63"
      And I write the family bundles
      Then the bundle of the family under "6" lists the claim as a member of "63"
      And the claim's bundle says it is classified under the code "63"

  @rule:publet-cli.bundle.family-anchor
  Rule: An anchor over a family is shown on a family below it, and on no other

    Scenario: An anchor over a family covers the families below it
      Given a directory holding a release and an anchor over the family under "----"
      When I write the family bundles from the directory
      Then the bundle of the family under "6" names the anchor
      And the bundle of the family under "-" names no anchor

  @rule:publet-cli.corpus.generation-signed
  Rule: Publishing signs the generation record with the corpus's key, and the signature is not a member

    @must-14.1.1
    Scenario: Publishing signs the generation record, which stays out of the membership
      Given a corpus with a key and one publet
      When I publish it
      Then the corpus's generation record is signed by its key with purpose "authored"
      And the signature is not a member of the generation
      When I publish it again with nothing changed
      Then the generation stays as it was

    @must-14.1.1
    Scenario: Advancing a generation signs the next record too
      Given a corpus with a key and one publet
      When I publish it
      And I revise the publet and publish it
      Then the corpus's generation record is signed by its key with purpose "authored"
      And the signature is not a member of the generation

  @rule:publet-cli.corpus.record-size
  Rule: A generation with more changes than one record holds is stated across several, each inside the object size limit

    @must-14.1.1 @must-4.5
    Scenario: A first publish of more than a record holds is stated across several
      Given a corpus with a key and a publet of 600 claims
      When I publish it
      Then the corpus has 2 generation records, each inside the object size limit and signed
      And the records chain from index 0, and their added lists are its members
      And every plumbing reader loads the corpus's objects
      When I revise the publet and publish it
      Then the generation is one past where it was

    @must-14.1.1 @must-4.5
    Scenario: Advancing by more than a record holds is stated across several
      Given a corpus with a key and one publet
      When I publish it
      And I add 600 claims to the publet and publish it
      Then the generation is 2 past where it was, with records inside the object size limit and signed

  @rule:publet-cli.domain.record-size
  Rule: `pub domain` states a large genesis across several records, each inside the object size limit

    @must-14.1.1 @must-4.5
    Scenario: pub domain states a large genesis across several records
      Given a directory of 1000 objects and a workspace with a key
      When I make a domain of the directory
      Then it succeeds
      And the directory has 2 generation records, each inside the object size limit and signed

  @rule:publet-cli.domain.signed
  Rule: `pub domain` signs its generation record when the workspace holds a key, and says so when it holds none

    @must-14.1.1
    Scenario: pub domain signs the genesis record where a key is held
      Given a directory of objects and a workspace with a key
      When I make a domain of the directory
      Then it succeeds
      And its generation record is signed by the key with purpose "authored"

    Scenario: pub domain says so where no key is held
      Given a directory of objects and a workspace with no key
      When I make a domain of the directory
      Then it succeeds
      And it prints "unsigned: this workspace has no key"
