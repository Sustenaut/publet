# Proofs

A [Lean](https://lean-lang.org) specification of two rules in `publet-core`,
and proofs about it.

| File | What is specified | What is proved |
| --- | --- | --- |
| `Publet/Head.lean` | The head of a canonical CBOR item: its major type and argument, in the shortest form | What is written reads back, and only what is written is read, so an integer never has two encodings |
| `Publet/Sign.lean` | The bytes a signature covers | A signature made for one purpose and target is never one for another |

```sh
make proofs        # x86-64 Linux; elsewhere, LEAN_HOME=<a Lean 4.36.0>
```

## What ties the proofs to the Rust

The proofs are about the specification, not about the Rust. `make proofs`
builds the specification as a program (`Answers.lean`) and asks it and
`publet-core` (`answers/`) the same questions, which must get the same
answers:

- **decode**: every integer of one or two bytes, every sixteen-bit one, and
  for each width its edges and 10,000 samples, each also cut short and with a
  byte left over;
- **encode**: the head of every major type at each width and either side of
  it, up to 2^64 - 1 for integers and to 2^16 + 1 for lengths;
- **signed message**: purposes with and without zero bytes, over targets that
  look like separators.

So this is evidence that the two agree, not a proof that they do. The next
step is to prove it: Aeneas translates `write_head` into Lean as it stands,
and a proof that it writes what `encodeHead` writes has been tried and holds.
It needs Mathlib, so it is not part of this build.

## What is not covered

- Strings, arrays and maps beyond their heads: UTF-8, NFC, key order and
  duplicate keys.
- Major type 7, `false`, `true`, `null` and the floats the profile refuses.
- Whether the signature algorithms are secure. What is proved is that the
  message is unambiguous.

## Adding a theorem

Add it under `Publet/`, with the id of the rule it proves in its doc comment,
as in `@rule:publet-core.sig.one-purpose`. `pubdep rules` lists which theorem
proves which rule, and refuses an id no feature has. Print the theorem's axioms
in `Axioms.lean`, and name it in `features/proofs.feature`. A `sorry` or an
axiom of its own fails there: Lean builds both without an error.
