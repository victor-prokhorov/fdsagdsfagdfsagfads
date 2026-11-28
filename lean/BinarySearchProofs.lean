/-
Proofs about the Lean code that Aeneas generated from
back/src/bin/binary_search_standalone.rs (see BinarySearchStandalone.lean).

* `binary_search_spec`: for every sorted slice, `binary_search` terminates
  without panicking or overflowing, and returns a correct answer.
* `binary_search_buggy_diverges`: `binary_search_buggy` loops forever on
  the slice `[1]` with needle `0`.

Nothing is admitted: both theorems use only Lean's standard axioms (checked by
`#print axioms` at the bottom).
-/
import BinarySearchStandalone
open Aeneas Aeneas.Std Result ControlFlow

namespace binary_search_standalone

/-- The slice is sorted in non-decreasing order. -/
def Sorted (s : Slice Std.I32) : Prop :=
  ∀ i j, i ≤ j → j < s.length → s.val[i]!.val ≤ s.val[j]!.val

/-- What a correct search returns. -/
def Correct (s : Slice Std.I32) (needle : Std.I32) : Option Std.Usize → Prop
  | some i => i.val < s.length ∧ s.val[i.val]! = needle
  | none   => ∀ j < s.length, s.val[j]! ≠ needle

/-- Loop invariant (same as the Verus proof): `left ≤ right ≤ len`, and the
needle is not outside `[left, right)`. -/
def Inv (s : Slice Std.I32) (needle : Std.I32) (p : Std.Usize × Std.Usize) : Prop :=
  p.1.val ≤ p.2.val ∧ p.2.val ≤ s.length ∧
  ∀ j < s.length, (j < p.1.val ∨ p.2.val ≤ j) → s.val[j]! ≠ needle

theorem binary_search_loop_spec (s : Slice Std.I32) (needle : Std.I32)
    (left right : Std.Usize) (hs : Sorted s) (hinv : Inv s needle (left, right)) :
    binary_search_loop s needle left right ⦃ r => Correct s needle r ⦄ := by
  unfold binary_search_loop
  apply loop.spec_decr_nat (fun p => p.2.val - p.1.val) (Inv s needle)
  · rintro ⟨l, r⟩ ⟨hlr, hr, hout⟩
    simp only at hlr hr hout
    simp only [binary_search_loop.body]
    split
    · step as ⟨d, hd⟩
      step as ⟨h, hh⟩
      step as ⟨mid, hmid⟩
      step as ⟨x, hx⟩
      have hmid_lt : mid.val < s.length := by scalar_tac
      have hxm : s.val[mid.val]! = x := by simp [hx, hmid_lt]
      split
      · -- found
        simp only [WP.spec_ok, Correct]
        exact ⟨hmid_lt, by rwa [hxm]⟩
      · split
        · -- x < needle: everything up to mid is < needle
          step as ⟨l1, hl1⟩
          refine ⟨⟨by scalar_tac, hr, ?_⟩, by scalar_tac⟩
          intro j hj hj'
          rcases hj' with hj' | hj'
          · intro heq
            have := hs j mid.val (by scalar_tac) hmid_lt
            rw [hxm, heq] at this
            scalar_tac
          · exact hout j hj (Or.inr hj')
        · -- x > needle: everything from mid on is > needle
          simp only [WP.spec_ok]
          refine ⟨⟨by scalar_tac, by scalar_tac, ?_⟩, by scalar_tac⟩
          intro j hj hj'
          rcases hj' with hj' | hj'
          · exact hout j hj (Or.inl hj')
          · intro heq
            have := hs mid.val j hj' hj
            rw [hxm, heq] at this
            have : x ≠ needle := by assumption
            scalar_tac
    · -- left = right: the needle is nowhere
      simp only [WP.spec_ok, Correct]
      intro j hj
      exact hout j hj (by scalar_tac)
  · exact hinv

/-- **Main theorem.** On any sorted slice, `binary_search` terminates
without panicking or overflowing and returns a correct result. -/
theorem binary_search_spec (s : Slice Std.I32) (needle : Std.I32) (hs : Sorted s) :
    binary_search s needle ⦃ r => Correct s needle r ⦄ := by
  unfold binary_search
  apply binary_search_loop_spec s needle _ _ hs
  refine ⟨by simp, by simp, ?_⟩
  intro j hj hj'
  simp at hj'
  scalar_tac

/-! ## The buggy version diverges -/

/-- The slice `[1]`. -/
def one : Slice Std.I32 := ⟨_, Data.ListN.ListN.fromList [1#i32], by scalar_tac⟩

@[simp] theorem one_val : one.val = [1#i32] := rfl

/-- The buggy loop body, as `loop` sees it. -/
abbrev buggyBody (p : Std.Usize × Std.Usize) :=
  match p with
  | (left1, right1) => binary_search_buggy_loop.body one 0#i32 left1 right1

/-- First iteration: `(0, 1)` → `(0, 0)` (since `1 > 0`, right := mid = 0). -/
theorem buggy_step_0_1 : buggyBody (0#usize, one.len) ⦃ r => r = cont (0#usize, 0#usize) ⦄ := by
  simp only [buggyBody, binary_search_buggy_loop.body]
  step*
  all_goals simp_all [one_val] <;> scalar_tac

/-- Then `(0, 0)` → `(0, 0)` forever: `0 <= 0` holds, mid = 0,
`haystack[0] = 1 > 0`, so right := mid = 0. No progress. -/
theorem buggy_step_0_0 : buggyBody (0#usize, 0#usize) ⦃ r => r = cont (0#usize, 0#usize) ⦄ := by
  simp only [buggyBody, binary_search_buggy_loop.body]
  step*
  all_goals simp_all [one_val] <;> scalar_tac

/-- From `(0, 0)` the loop never returns. Proved by fixpoint induction:
if `f (0, 0)` diverges then so does one more unrolling of the loop. -/
theorem buggy_loop_0_0_diverges :
    WP.dspec (loop buggyBody (0#usize, 0#usize)) (fun _ => False) := by
  apply loop.fixpoint_induct buggyBody (fun f => WP.dspec (f (0#usize, 0#usize)) (fun _ => False))
  · exact WP.dspec_func_admissible _ _
  · intro f ih
    apply WP.dspec_bind (WP.spec_dspec _ _ _ buggy_step_0_0)
    rintro _ rfl
    exact ih

/-- **`binary_search_buggy [1] 0` never returns**: it neither returns a value
nor panics. (`dspec m (fun _ => False)` holds only when `m` diverges.) -/
theorem binary_search_buggy_diverges :
    WP.dspec (binary_search_buggy one 0#i32) (fun _ => False) := by
  unfold binary_search_buggy binary_search_buggy_loop
  show WP.dspec (loop buggyBody (0#usize, one.len)) _
  rw [loop]
  apply WP.dspec_bind (WP.spec_dspec _ _ _ buggy_step_0_1)
  rintro _ rfl
  exact buggy_loop_0_0_diverges

end binary_search_standalone

#print axioms binary_search_standalone.binary_search_spec
#print axioms binary_search_standalone.binary_search_buggy_diverges
