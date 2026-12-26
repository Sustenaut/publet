@scenario @must-13.2
Feature: A node keeps what it has declared
  Within a declared set, service is unconditional and ceasing to serve
  requires a published tombstone. Outside it, a node owes nothing.

  Background:
    Given an empty store

  @rule:publet-store.store.keeps-declared
  Rule: Garbage collection keeps what a declared domain names and removes the rest

    Scenario: Garbage collection keeps declared members and discards the rest
      Given two objects in the store
      And the first is declared as a domain member
      When garbage is collected
      Then the first object is still held
      And the second object is gone
      And the domain manifest is still held

    Scenario: A declared member cannot be removed silently
      Given two objects in the store
      And the first is declared as a domain member
      When garbage is collected twice
      Then the first object is still held

    Scenario: Objects outside every declared set are collected
      Given two objects in the store
      When garbage is collected
      Then the store is empty

  @rule:publet-store.store.read-back
  Rule: What is stored verifies against its identifier when read back

    Scenario: Stored bytes are verified against their identifier on the way out
      Given two objects in the store
      When the first object is read back
      Then it verifies against the identifier it was stored under

  @rule:publet-store.store.scan
  Rule: An integrity scan of a healthy store finds nothing

    Scenario: An integrity scan passes on a healthy store
      Given two objects in the store
      When the store is scanned
      Then the scan reports no findings

  @rule:publet-store.store.one-command
  Rule: A store that one command has open refuses another, and says why

    Scenario: A store-backed command explains why it cannot be piped
      Given two objects in the store
      When two store commands are run against the same store at once
      Then the failure explains that the store is already open

  @rule:publet-store.store.held-once
  Rule: An object is held once, under its sha2-384 name, and never under a name its bytes do not hash to

    Scenario: An object added without a name is named as pub names what it writes
      When an object is added without a name
      Then it is held once, under its sha2-384 name

    Scenario: An object added under the name it was fetched by is held once, under that name
      When an object is added under its sha2-384 name
      And it is added again under that name
      Then it is held once, under its sha2-384 name

    Scenario: A name the bytes do not hash to is refused
      When an object is added under another object's name
      Then it fails
      And nothing is held
