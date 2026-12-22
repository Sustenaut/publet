Feature: the specification's theorems are proved
  Lean checks every proof when it builds them. A proof can still rest on an
  assumption: `sorry` leaves a gap Lean only warns of, and an `axiom` adds
  what it likes. So each theorem is asked what it rests on.

  Scenario Outline: <theorem> rests on Lean's own axioms alone
    When Lean is asked what "<theorem>" rests on
    Then it rests on nothing but propext, Classical.choice and Quot.sound

    Examples: an integer has one encoding
      | theorem                   |
      | Publet.Head.decode_encode |
      | Publet.Head.encode_decode |

    Examples: a signature for one purpose and target is for no other
      | theorem                       |
      | Publet.Sign.message_injective |
