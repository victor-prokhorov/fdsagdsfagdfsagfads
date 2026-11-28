---------------------------- MODULE BinarySearch ----------------------------
(* Models both Rust implementations in back/src/services.rs, 0-indexed like
   Rust. TLC checks EVERY sorted haystack of length 0..MAX_LEN over values
   1..MAX_VALUE, and every needle in 0..MAX_VALUE+1 (so absent needles below,
   between and above the stored values are all covered). *)
EXTENDS Integers, Sequences

CONSTANTS MAX_LEN, MAX_VALUE, IMPL      \* IMPL is "CORRECT" or "BUGGY"

VARIABLES haystack, needle, left, right, mid, result, pc
vars == <<haystack, needle, left, right, mid, result, pc>>

NONE == -1
At(i) == haystack[i + 1]                \* Rust haystack[i]
Contains(n) == \E i \in 1..Len(haystack) : haystack[i] = n

SortedSeqs == UNION { {s \in [1..n -> 1..MAX_VALUE] :
                        \A i \in 1..n-1 : s[i] <= s[i+1]} : n \in 0..MAX_LEN }

Init ==
    /\ haystack \in SortedSeqs
    /\ needle \in 0..MAX_VALUE + 1
    /\ left = 0 /\ right = Len(haystack) /\ mid = 0
    /\ result = NONE /\ pc = "loop"

\* Loop head: test the condition and compute mid.
LoopHead ==
    /\ pc = "loop"
    /\ IF IMPL = "CORRECT"
       THEN IF left < right
            THEN mid' = left + (right - left) \div 2 /\ pc' = "access"
            ELSE pc' = "done" /\ UNCHANGED mid
       ELSE IF left <= right                              \* Bug 1
            THEN LET m == (left + right) \div 2 IN        \* Bug 2
                 /\ mid' = m
                 /\ pc' = IF m >= Len(haystack) THEN "done" ELSE "access"  \* Bug 3
            ELSE pc' = "done" /\ UNCHANGED mid
    /\ UNCHANGED <<haystack, needle, left, right, result>>

\* Loop body: read haystack[mid] and narrow the range.
Body ==
    /\ pc = "access"
    /\ IF At(mid) = needle
       THEN result' = mid /\ pc' = "done" /\ UNCHANGED <<left, right>>
       ELSE IF At(mid) < needle
            THEN left' = mid + 1 /\ pc' = "loop" /\ UNCHANGED <<right, result>>
            ELSE right' = mid    /\ pc' = "loop" /\ UNCHANGED <<left, result>>
    /\ UNCHANGED <<haystack, needle, mid>>

Finished == pc = "done" /\ UNCHANGED vars

Next == LoopHead \/ Body \/ Finished
Spec == Init /\ [][Next]_vars /\ WF_vars(LoopHead \/ Body)

-----------------------------------------------------------------------------
TypeOK == pc \in {"loop", "access", "done"} /\ result \in {NONE} \cup 0..MAX_LEN

\* Every array read is in bounds (otherwise Rust would panic).
InBounds == pc = "access" => mid \in 0..Len(haystack) - 1

\* When the function returns, the answer is right.
Correct ==
    pc = "done" =>
        IF result = NONE THEN ~Contains(needle) ELSE At(result) = needle

\* The loop invariant the Verus proof uses.
LoopInvariant ==
    /\ 0 <= left /\ left <= right /\ right <= Len(haystack)
    /\ \A i \in 0..Len(haystack) - 1 :
          (i < left \/ i >= right) => At(i) # needle

\* The function always returns.
Termination == <>(pc = "done")
=============================================================================
