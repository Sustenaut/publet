/-!
The message a signature covers (publet specification, the domain separation of
Section 4.4's signatures): `domain 0 purpose 0 target`, refused when the
purpose holds a zero byte.
-/
namespace Publet.Sign
abbrev Bytes := List UInt8

/-- The bytes that are signed, or none for a purpose that is refused. -/
def message (domain purpose target : Bytes) : Option Bytes :=
  if (0 : UInt8) ∈ purpose then none else some (domain ++ 0 :: purpose ++ 0 :: target)

/-- Only one split at a zero byte leaves no zero before it. -/
theorem split_unique (p q s t : Bytes) (hp : (0 : UInt8) ∉ p) (hq : (0 : UInt8) ∉ q)
    (h : p ++ 0 :: s = q ++ 0 :: t) : p = q ∧ s = t := by
  induction p generalizing q with
  | nil => cases q with
    | nil => simpa using h
    | cons b q => simp at h hq; exact absurd h.1 hq.1
  | cons a p ih => cases q with
    | nil => simp at h hp; exact absurd h.1.symm hp.1
    | cons b q =>
      simp only [List.cons_append, List.cons.injEq, List.mem_cons, not_or] at h hp hq
      obtain ⟨rfl, h2⟩ := ih q hp.2 hq.2 h.2
      exact ⟨by rw [h.1], h2⟩

/-- @rule:publet-core.sig.one-purpose
One signed message can be read back in only one way: a signature made for one purpose and
target is never a signature for another. -/
theorem message_injective (d p q s t m : Bytes) (h1 : message d p s = some m)
    (h2 : message d q t = some m) : p = q ∧ s = t := by
  unfold message at h1 h2
  split at h1 <;> split at h2 <;> simp_all
  rename_i hp hq
  have h := h1.trans h2.symm
  simp only [List.append_cancel_left_eq, List.cons.injEq, true_and] at h
  exact split_unique p q s t hp hq h
end Publet.Sign
