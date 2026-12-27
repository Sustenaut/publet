@porcelain @must-14.1
Feature: Project corpora build on parent corpora they are pinned to
  A corpus is a workspace whose objects form a Section 14.1 domain, built
  from named sources. A child names a parent's publet as `alias:slug`,
  never by a bare slug, and is pinned to the parent generation it built
  against. What it reaches in a parent is copied in at identical
  identifiers, so the child stands alone. Building makes unsigned drafts;
  publishing signs and exports them and advances the corpus's generation.

  Background:
    Given a parent corpus "base" declaring the publet "tool.x" at version "1.0"
    And a child corpus "proj" whose publet cites "base:tool.x#identity"

  @rule:publet-cli.corpus.parent-copied
  Rule: A child holds a copy of what it cites in a parent, and is read without the parent

    Scenario: A child copies what it reaches and reads without its parent
      When I publish the child
      Then it succeeds
      And the child's objects include the parent's "tool.x#identity" claim
      And the child reads its publet with the parent directory moved away

  @rule:publet-cli.corpus.parent-alias
  Rule: A parent's publet is cited only by the parent's alias

    Scenario: A parent's publet is never reached by a bare name
      When the child's publet cites "tool.x" and I build the child
      Then it fails
      And stderr mentions "write `base:tool.x`"

  @rule:publet-cli.corpus.parent-missing
  Rule: A parent that is not checked out stops the build, which says where it should be

    Scenario: A parent that is not checked out is named, with where it should be
      When I publish the child
      And I build the child with the parent directory moved away
      Then it fails
      And stderr mentions "parent `base` is not at"

  @rule:publet-cli.corpus.pinned
  Rule: A child stays on the parent generation it was built on until it upgrades

    Scenario: A child learns its parent moved on, and upgrades when it chooses
      When I publish the child
      And the parent's "tool.x" becomes version "1.1" and the parent is rebuilt
      And I ask the child's corpus status
      Then it prints "1 generation(s) ahead"
      And it prints "base:tool.x#identity has a newer version"
      When I publish the child again
      Then it prints "membership unchanged"
      When I upgrade the child and publish it again
      Then it prints "published  doc"
      And the child's generation is 1

    Scenario: An import newer than the pin is refused until the child upgrades
      When I publish the child
      And the parent declares a new publet "tool.y" and is rebuilt
      And the child's publet also cites "base:tool.y" and I build the child
      Then it fails
      And stderr mentions "pub corpus upgrade base"

  @rule:publet-cli.corpus.proposal
  Rule: Superseding a parent's publet is a proposal, unless the parent delegated its lineage

    Scenario: Superseding a parent's publet proposes, unless the parent delegated
      When the child supersedes the parent's "tool.x" and I dry-run the child
      Then the superseding publet is reported "draft-proposal"
      When the parent delegates its lineage to the child's key and is rebuilt
      And I upgrade the child and dry-run it
      Then the superseding publet is reported "draft"

  @rule:publet-cli.corpus.parent-signed
  Rule: A parent is refused when its newest generation alone lost its signature, or when nobody signed a generation after its first

    @must-14.1.1
    Scenario: A parent whose newest generation lost its signature is refused
      When I publish the child
      And the parent's "tool.x" becomes version "1.1" and the parent is rebuilt
      And the signature of the parent's newest generation record is removed
      And I upgrade the child
      Then the child is refused, naming "is unsigned, after an earlier generation"

    @must-14.1.1
    Scenario: A parent that gained a generation and that nobody signed is refused
      When I publish the child
      And the parent's "tool.x" becomes version "1.1" and the parent is rebuilt
      And the signatures of all the parent's generation records are removed
      And I upgrade the child
      Then the child is refused, naming "is after those the domain's manifest covers"

    @must-14.1.1
    Scenario: A signature on the parent's newest generation covers those before it
      When I publish the child
      And the parent's "tool.x" becomes version "1.1" and the parent is rebuilt
      And the signatures of all the parent's generation records are removed
      And the parent signs its newest generation record again
      And I upgrade the child
      Then it succeeds
      And stderr mentions "1 unsigned generation(s)"

    @must-14.1.1
    Scenario: A parent whose generations are all signed is read without a warning
      When I publish the child
      And the parent's "tool.x" becomes version "1.1" and the parent is rebuilt
      And I upgrade the child
      Then the child is not refused, and no unsigned generation is mentioned

  @rule:publet-cli.corpus.rotation
  Rule: A corpus revises its own publets after its key is rotated, which needs the old key's secret

    Scenario: After a key rotation, the corpus still revises its own publets
      When the parent's key is rotated to one labelled "Parent release key"
      And the parent's "tool.x" becomes version "1.1" and I dry-run the parent
      Then the publet "tool.x" is reported "draft"
      When I publish the parent
      Then the parent's objects include its new key and the two rotation signatures
      And the parent's old secret is kept under .publet/retired

    Scenario: Rotating needs the secret of the key it rotates
      When the parent's secret key is replaced by another key's
      And I rotate the parent's key
      Then it fails
      And stderr mentions "is not the secret of"

  @rule:publet-cli.corpus.fresh-checkout
  Rule: A checkout that has only what is committed and the key publishes what the original one does

    Scenario: A fresh checkout holding only the key publishes what the long-lived one does
      When I publish the child
      And I check the child out afresh, with only its key and author
      And the child's publet is retitled and I publish both checkouts
      Then both checkouts hold the same objects and the same lock, but for their own signatures

  @rule:publet-cli.corpus.import
  Rule: An empty store is filled from the committed objects, and an object that does not hash to its name is refused

    Scenario: pub corpus import fills an empty store, and then has nothing to add
      When I publish the child
      And I check the child out afresh, with only its key and author
      And I import the fresh checkout's objects twice
      Then the first import added every committed object and the second none

    Scenario: A committed object that does not hash to its name is refused, and named
      When I publish the child
      And I check the child out afresh, with only its key and author
      And one committed object of the fresh checkout is altered
      And I build the fresh checkout
      Then it fails
      And stderr names the altered object's file

  @rule:publet-cli.corpus.map
  Rule: The network map shows both corpora, the citation between them and the external source

    Scenario: The network map spans both corpora and the external source
      When I publish the child
      And I map the child's corpus as JSON
      Then the map holds corpora "proj" and "base"
      And the map shows "proj" citing "base"
      And the map shows an external link to "https://example.org/x"

  @rule:publet-cli.render.no-pipeline
  Rule: A publet that names no render pipeline is not rendered

    Scenario: Rendering inside a corpus reads the corpus's own lock
      When I publish the child
      And I check the child's publet for rendering
      Then it fails
      And stderr mentions "names no render pipeline"
