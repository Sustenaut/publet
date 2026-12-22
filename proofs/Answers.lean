import Publet

/-!
The specification as a program, so that it can be asked what publet-core is
asked. One question a line, bytes in hex, one answer a line:

- `decode BYTES`: the integer's head, as `MAJOR ARGUMENT`, or `no`
- `head MAJOR ARGUMENT`: the head's bytes
- `message PURPOSE TARGET`: the signed bytes, or `no`
-/

def digit (c : Char) : Nat := if c.toNat ≥ 97 then c.toNat - 87 else c.toNat - 48

def unhex : List Char → List UInt8
  | a :: b :: rest => UInt8.ofNat (digit a * 16 + digit b) :: unhex rest
  | _ => []

def hex (bytes : List UInt8) : String :=
  let char n := Char.ofNat (if n < 10 then 48 + n else 87 + n)
  String.ofList (bytes.flatMap fun b => [char (b.toNat / 16), char (b.toNat % 16)])

/-- `pub/v1/sig`, the domain publet-core signs under. -/
def domain : List UInt8 := "pub/v1/sig".toUTF8.toList

def answer (question : String) : String :=
  match question.splitOn " " with
  | ["decode", bytes] =>
    match Publet.Head.decodeHead (unhex bytes.toList) with
    | some (major, argument, []) => s!"{major} {argument}"
    | _ => "no"
  | ["head", major, argument] => hex (Publet.Head.encodeHead major.toNat! argument.toNat!)
  | ["message", purpose, target] =>
    ((Publet.Sign.message domain (unhex purpose.toList) (unhex target.toList)).map hex).getD "no"
  | _ => "what?"

partial def main : IO Unit := do
  let input ← (← IO.getStdin).getLine
  unless input.isEmpty do
    IO.println (answer (input.dropEndWhile (· == '\n')).toString)
    main
