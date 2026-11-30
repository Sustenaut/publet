Feature: An ignored advisory is ignored until a day, and no longer
  cargo-deny's ignores have no end date of their own, so this gives them one:
  each reason says "until YYYY-MM-DD". OSV's have ignoreUntil, and the two
  lists must agree, so neither outlives the other.

  Scenario: Every advisory deny.toml ignores has a day, not yet come
    When I read the advisories deny.toml ignores
    Then each says until when, and that day has not come

  Scenario Outline: OSV ignores the same advisories until the same day, for <lock>
    When I read the advisories deny.toml ignores
    Then the OSV ignores beside "<lock>" are the same, until the same days

    Examples:
      | lock            |
      | Cargo.lock      |
      | fuzz/Cargo.lock |

  Scenario: Builds here leave out the AVX-512 backend
    When I read the cargo configuration
    Then builds for x86_64 use curve25519-dalek's simd backend
