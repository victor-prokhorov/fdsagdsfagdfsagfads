# Binary search, verified five ways

A correct and a buggy binary search in Rust (`back/src/services.rs`), checked
with TLA+, Verus, Kani, PropTest and Aeneas. The correct version passes every
check. The buggy one fails every check that can see the bug.

```bash
./run_all_verifications.sh   # exits non-zero if any result is unexpected
```

The results of the last run are saved in
[`verification-output/summary.txt`](verification-output/summary.txt), with
the full log of each check next to it.

## The buggy version

```rust
while left <= right {              // bug 1: should be `<`
    let mid = (left + right) / 2;  // bug 2: should be left + (right - left) / 2
    if mid >= haystack.len() {     // bug 3: hides bug 1's out-of-bounds panic
        return None;
    }
    ...
}
```

The result: it **hangs** whenever the needle is absent and smaller than the
largest element. For example, `[1, 3, 5, 7, 9]` searching for `4` or `0`
hangs. Searching for `5` or `10` works, so an ordinary test can easily miss
the bug.

Bug 2 is a real bug in languages with 32-bit indices, such as Java. In Rust a
slice of `i32` can't have more than `isize::MAX / 4` elements, so
`left + right` can't overflow. Verus still flags it because its `usize`
model doesn't include that limit.

## What each tool proves

| Tool | Scope | Correct | Buggy |
|---|---|---|---|
| **TLA+** (`tlaplus/`) | Every sorted array of length 0–5 with values 1–5, needles 0–6 (1,764 inputs) | In bounds, correct result, always terminates | Termination violated, with a counterexample trace |
| **Verus** | All inputs, unbounded proof | Loop invariant and postcondition proved | Rejected: `decreases`, invariant, overflow |
| **Kani** | Every array of length 0–5, any `i32` values | Found ⇔ present, index correct | Unwinding assertion fails (infinite loop) |
| **PropTest** | 256 random cases through the HTTP API, half with a present needle | Pass | Not run (it would hang the test suite) |
| **Aeneas + Lean** (`lean/`) | All inputs; machine-checked proof about the Rust code translated to Lean | Proved: on every sorted slice it terminates, never panics or overflows, and returns a correct answer | Proved to loop forever on `[1]` with needle `0` |

What each tool actually checks:

- **Kani, PropTest and Aeneas/Lean** check the shipped code in
  `back/src/search.rs`. The server and the Aeneas input both `include!` it.
  The script regenerates the Lean translation on every run, re-checks the
  proofs against it, and requires both theorems to use only Lean's standard
  axioms.
- **Verus** checks annotated copies (`back/src/services.rs` and
  `back/verus/binary_search_buggy.rs`). `back/check_copies.py` fails the run
  if their code, with annotations stripped, differs from `search.rs`.
- **TLA+** checks a hand-written model of the algorithm, not the Rust code.

## Running the tools one at a time

```bash
cd tlaplus && java -jar tla2tools.jar -config Correct.cfg BinarySearch.tla   # or Buggy.cfg
cd back && verus --crate-type=lib src/services.rs
cd back && cargo kani --harness services::verification::needle_is_inside_the_haystack --exact
cd back && cargo test
cd lean && lake build BinarySearchStandalone && lake env lean BinarySearchProofs.lean
cd back && cargo run --release --bin binary_search_standalone   # shows the hang
```

Tool paths can be overridden with `VERUS=`, `CHARON=` and `AENEAS=`. TLC
runs in Docker (`eclipse-temurin:11-jre`). Lean comes from
[elan](https://github.com/leanprover/elan). On the first build, run
`lake exe cache get` in `lean/` to download prebuilt Mathlib.
