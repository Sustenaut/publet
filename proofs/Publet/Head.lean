/-!
The head of a canonical CBOR item: its major type and its argument (publet
specification, Section 4.1). `encodeHead` writes one and `decodeHead` reads
one, refusing any that is not in the shortest form.

The two theorems at the end are why an object has one identifier: what is
written reads back (`decode_encode`), and only what is written is read
(`encode_decode`), so no value has a second encoding.

Major types 0 to 6 follow these rules. Major type 7, whose arguments are simple
values and floats, has its own, which are not modelled here.
-/
namespace Publet.Head

abbrev Bytes := List UInt8

/-- Big-endian, `n` bytes. -/
def be : Nat → Nat → Bytes
  | 0, _ => []
  | n+1, a => UInt8.ofNat (a / 256^n) :: be n (a % 256^n)

/-- Big-endian bytes, read back. -/
def unbe : Bytes → Nat
  | [] => 0
  | b :: bs => b.toNat * 256^bs.length + unbe bs

/-- How many argument bytes the shortest form needs. -/
def width (a : Nat) : Nat :=
  if a < 24 then 0 else if a < 2^8 then 1 else if a < 2^16 then 2 else if a < 2^32 then 4 else 8

/-- The additional information that says so, or holds the argument itself. -/
def info (a : Nat) : Nat :=
  if a < 24 then a else if a < 2^8 then 24 else if a < 2^16 then 25 else if a < 2^32 then 26 else 27

/-- Write a head in its shortest form. -/
def encodeHead (major a : Nat) : Bytes := UInt8.ofNat (major * 32 + info a) :: be (width a) a

/-- How many argument bytes follow, by the additional information. -/
def extra (i : Nat) : Option Nat :=
  if i < 24 then some 0 else if i = 24 then some 1 else if i = 25 then some 2
  else if i = 26 then some 4 else if i = 27 then some 8 else none

/-- Read one head; refuse anything that is not the shortest form. -/
def decodeHead : Bytes → Option (Nat × Nat × Bytes)
  | [] => none
  | b :: rest =>
    let major := b.toNat / 32
    let i := b.toNat % 32
    match extra i with
    | none => none
    | some n =>
      if rest.length < n then none else
      let a := if i < 24 then i else unbe (rest.take n)
      if width a = n then some (major, a, rest.drop n) else none

theorem be_length (n a : Nat) : (be n a).length = n := by
  induction n generalizing a <;> simp [be, *]

theorem unbe_be (n a : Nat) (h : a < 256^n) : unbe (be n a) = a := by
  induction n generalizing a with
  | zero => simp [be, unbe] at *; omega
  | succ n ih =>
    have hp : 0 < 256^n := Nat.pow_pos (by decide)
    have hq : a / 256^n < 256 := by
      rw [Nat.div_lt_iff_lt_mul hp]; rw [Nat.pow_succ] at h; rw [Nat.mul_comm]; exact h
    simp only [be, unbe, be_length, ih _ (Nat.mod_lt _ hp)]
    rw [UInt8.toNat_ofNat_of_lt' (by simpa [UInt8.size] using hq)]
    exact Nat.div_add_mod' a _

theorem unbe_lt (bs : Bytes) : unbe bs < 256^bs.length := by
  induction bs with
  | nil => simp [unbe]
  | cons b bs ih =>
    have hb := b.toNat_lt
    simp only [unbe, List.length_cons, Nat.pow_succ]
    calc _ < b.toNat * 256^bs.length + 256^bs.length := by omega
      _ = (b.toNat + 1) * 256^bs.length := by rw [Nat.succ_mul]
      _ ≤ 256 * 256^bs.length := Nat.mul_le_mul_right _ (by omega)
      _ = _ := Nat.mul_comm _ _

theorem be_unbe (bs : Bytes) : be bs.length (unbe bs) = bs := by
  induction bs with
  | nil => rfl
  | cons b bs ih =>
    have h := unbe_lt bs
    have hp : 0 < 256^bs.length := Nat.pow_pos (by decide)
    simp only [List.length_cons, be, unbe]
    rw [Nat.mul_comm, Nat.mul_add_div hp, Nat.div_eq_of_lt h, Nat.mul_add_mod, Nat.mod_eq_of_lt h, ih]
    simp

/-- @rule:publet-core.cbor.decode.shortest-integers
What is written reads back, whatever follows it. -/
theorem decode_encode (m a : Nat) (rest : Bytes) (hm : m < 8) (ha : a < 2^64) :
    decodeHead (encodeHead m a ++ rest) = some (m, a, rest) := by
  have hi : info a < 32 := by unfold info; split <;> (try split) <;> (try split) <;> (try split) <;> omega
  have hb : (UInt8.ofNat (m * 32 + info a)).toNat = m * 32 + info a :=
    UInt8.toNat_ofNat_of_lt' (by simp [UInt8.size]; omega)
  have hd : (m * 32 + info a) / 32 = m := by omega
  have hr : (m * 32 + info a) % 32 = info a := by omega
  have he : extra (info a) = some (width a) := by
    unfold info width extra; repeat' split
    all_goals first | rfl | omega
  have hw : a < 256 ^ width a ∨ a < 24 := by
    unfold width; repeat' split
    all_goals first | (right; assumption) | (left; omega)
  have hv : (if info a < 24 then info a else unbe (be (width a) a)) = a := by
    by_cases h : a < 24
    · simp [info, h]
    · have h1 : ¬ info a < 24 := by unfold info; repeat' split
                                    all_goals omega
      rw [ite_eq_right h1]; exact unbe_be _ _ (hw.resolve_right h)
  simp only [encodeHead, List.cons_append, decodeHead, hb, hd, hr, he]
  have hl := be_length (width a) a
  rw [ite_eq_right (by simp [hl])]
  rw [List.take_append_of_le_length (by omega), List.drop_append_of_le_length (by omega)]
  rw [List.take_of_length_le (by omega), List.drop_of_length_le (by omega), hv]
  simp

/-- @rule:publet-core.cbor.decode.shortest-integers
Any bytes the decoder accepts are the bytes the encoder writes.
So one value can never have two encodings, and so never two ids. -/
theorem encode_decode (bs rest : Bytes) (m a : Nat) (h : decodeHead bs = some (m, a, rest)) :
    encodeHead m a ++ rest = bs := by
  cases bs with
  | nil => simp [decodeHead] at h
  | cons b tl =>
    simp only [decodeHead] at h
    cases hn : extra (b.toNat % 32) with
    | none => simp [hn] at h
    | some n =>
      simp only [hn] at h
      by_cases hlen : tl.length < n
      · simp [hlen] at h
      simp only [hlen, ite_false] at h
      generalize hv : (if b.toNat % 32 < 24 then b.toNat % 32 else unbe (tl.take n)) = v at h
      by_cases hw : width v = n
      · simp only [hw, ite_true, Option.some.injEq, Prod.mk.injEq] at h
        obtain ⟨rfl, rfl, rfl⟩ := h
        have hbt := b.toNat_lt
        have hi : info v = b.toNat % 32 := by
          have h2 : b.toNat % 32 < 24 → v = b.toNat % 32 := by intro h; simp [h] at hv; omega
          clear hv
          unfold extra at hn; unfold width at hw; unfold info
          repeat' split at hn
          all_goals (first | (cases hn; done) | skip)
          all_goals (simp only [Option.some.injEq] at hn)
          all_goals (repeat' split at hw)
          all_goals (repeat' split)
          all_goals omega
        have hbyte : UInt8.ofNat (b.toNat / 32 * 32 + b.toNat % 32) = b := by
          rw [Nat.div_add_mod']; simp
        simp only [encodeHead, hi, hw, hbyte, List.cons_append, List.cons.injEq, true_and]
        by_cases hs : b.toNat % 32 < 24
        · have : n = 0 := by unfold extra at hn; simp [hs] at hn; omega
          subst this; simp [be]
        · simp only [hs, ite_false] at hv
          have hl : (tl.take n).length = n := by simp; omega
          have := be_unbe (tl.take n)
          rw [hl, hv] at this; rw [this]; exact List.take_append_drop n tl
      · simp [hw] at h

/-- Without the shortest-form check the property is false: 5 as `18 05`. -/
example : decodeHead [0x18, 0x05] = none := by decide
example : encodeHead 0 5 = [0x05] := by decide

end Publet.Head
