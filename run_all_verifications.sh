#!/usr/bin/env bash
# Runs every check. The correct implementation must PASS each one and the
# buggy implementation must FAIL each one. Exits non-zero on any mismatch.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
VERUS="${VERUS:-$(command -v verus || echo "$HOME/verus-install/verus")}"
CHARON="${CHARON:-$(command -v charon || echo "$HOME/charon/bin/charon")}"
AENEAS="${AENEAS:-$(command -v aeneas || echo "$HOME/aeneas/bin/aeneas")}"
export PATH="$HOME/.elan/bin:$PATH"   # lake / lean via elan
# Full log of every check plus summary.txt end up here (overwritten each run).
LOG="$ROOT/verification-output"
rm -rf "$LOG" && mkdir -p "$LOG"

G='\033[32m' R='\033[31m' B='\033[1m' N='\033[0m'
failures=0

# say: print to the terminal and append (without colours) to summary.txt
say() { echo -e "$@"; echo -e "$@" | sed 's/\x1b\[[0-9;]*m//g' >> "$LOG/summary.txt"; }

# check <name> <expect: pass|fail> <command...>
check() {
    local name=$1 expect=$2; shift 2
    local log="$LOG/${name//[^a-zA-Z0-9]/_}.log"
    local line; line=$(printf '  %-48s' "$name")
    if "$@" >"$log" 2>&1; then got=PASS; else got=FAIL; fi
    if [[ $got == "${expect^^}" ]]; then
        say "$line ${G}$got${N} (as expected)"
    else
        say "$line ${R}$got — UNEXPECTED, expected ${expect^^}${N}  (see ${log#$ROOT/})"
        failures=$((failures + 1))
    fi
}

tlc() {
    docker run --rm -u "$(id -u):$(id -g)" -v "$ROOT/tlaplus:/work" -w /work \
        eclipse-temurin:11-jre java -XX:+UseParallelGC -jar tla2tools.jar \
        -workers auto -metadir /tmp/tlc -config "$1" BinarySearch.tla
}
# fails_with <pattern> <command...>: "fails" only if the command fails AND
# prints <pattern>, so a crash or compile error can't pass as the bug.
fails_with() {
    local pattern=$1 out; shift
    if out=$("$@" 2>&1); then echo "$out"; return 0; fi
    echo "$out"; ! grep -q -- "$pattern" <<<"$out"
}
kani() { (cd "$ROOT/back" && cargo kani --harness "services::verification::$1" --exact); }
# The buggy harness must fail with exactly one failed check: the loop in
# binary_search_buggy not terminating (not a panic or a harness problem).
kani_buggy() {
    local out; out=$(kani buggy_terminates 2>&1); local rc=$?
    echo "$out"
    ((rc != 0)) || return 0
    local failed; failed=$(grep -A1 "^Failed Checks:" <<<"$out")
    [[ $(grep -c "^Failed Checks:" <<<"$failed") == 1 ]] &&
        grep -q "^Failed Checks: unwinding assertion loop" <<<"$failed" &&
        grep -q "in services::binary_search_buggy$" <<<"$failed" && return 1
    return 0
}
aeneas_translate() (
    cd "$ROOT/back" || exit 1
    "$CHARON" rustc --preset=aeneas --opaque 'binary_search_standalone::main' \
        --dest-file binary_search_standalone.llbc \
        -- --crate-type bin src/bin/binary_search_standalone.rs || exit 1
    local out; out=$("$AENEAS" -backend lean -dest ../lean binary_search_standalone.llbc 2>&1)
    echo "$out"
    grep -q "Generated: .*BinarySearchStandalone.lean" <<<"$out" && ! grep -q "partial file" <<<"$out"
)
# Check the proofs against the freshly generated code. Both theorems must
# depend on exactly Lean's three standard axioms (no sorry, no axiom of our
# own, no native_decide), and the proof file may not declare escape hatches.
lean_proofs() (
    cd "$ROOT/lean" && lake build BinarySearchStandalone || exit 1
    if grep -nE '^\s*(axiom|opaque)\b|\b(sorry|admit|native_decide|implemented_by|extern)\b' BinarySearchProofs.lean; then
        echo "forbidden construct in BinarySearchProofs.lean"; exit 1
    fi
    local out; out=$(lake env lean BinarySearchProofs.lean 2>&1); local rc=$?
    echo "$out"
    ((rc == 0)) && ! grep -qiE "sorry|error" <<<"$out" || exit 1
    local thm
    for thm in binary_search_spec binary_search_buggy_diverges; do
        grep -qxF "'binary_search_standalone.$thm' depends on axioms: [propext, Classical.choice, Quot.sound]" <<<"$out" ||
            { echo "unexpected axioms for $thm"; exit 1; }
    done
)
# The demo must show the correct answers and the buggy hangs.
DEMO_EXPECTED='needle  5: correct = Some(2)
           buggy   = Some(2)
needle 10: correct = None
           buggy   = None
needle  4: correct = None
           buggy   = HANGS (no answer after 500ms)
needle  0: correct = None
           buggy   = HANGS (no answer after 500ms)'
demo() {
    local out; out=$(cd "$ROOT/back" && cargo run -q --release --bin binary_search_standalone 2>&1)
    echo "$out"
    [[ $out == "$DEMO_EXPECTED" ]]
}

say "${B}1. TLA+ (TLC): all sorted arrays len 0-5, values 1-5, needles 0-6${N}"
check "correct: safety, correctness, termination" pass tlc Correct.cfg
check "buggy: termination violated"               fail fails_with "Temporal property Termination was violated" tlc Buggy.cfg

say "${B}2. Verus: unbounded proof (SMT) of an annotated copy${N}"
check "copies identical to src/search.rs"   pass python3 -I "$ROOT/back/check_copies.py"
check "correct: src/services.rs"            pass "$VERUS" --crate-type=lib "$ROOT/back/src/services.rs"
check "buggy: back/verus/binary_search_buggy.rs" fail fails_with "decreases not satisfied" "$VERUS" --crate-type=lib "$ROOT/back/verus/binary_search_buggy.rs"

say "${B}3. Kani: bounded model checking, every array len 0-5, any i32${N}"
check "correct: needle present => found"    pass kani needle_is_inside_the_haystack
check "correct: needle absent => None"      pass kani needle_is_not_inside_the_haystack
check "buggy: terminates"                   fail kani_buggy

say "${B}4. PropTest + HTTP tests${N}"
check "cargo test"                          pass bash -c "cd '$ROOT/back' && cargo test"

say "${B}5. Aeneas + Lean: proofs about the Rust code translated to Lean${N}"
check "charon + aeneas generate Lean"       pass aeneas_translate
check "correct: proved, buggy: proved to hang" pass lean_proofs

say "${B}6. Runtime demo${N}"
check "correct answers, buggy hangs on 4 and 0" pass demo
say "$(sed 's/^/    /' "$LOG/correct_answers__buggy_hangs_on_4_and_0.log")"

say
if ((failures == 0)); then
    say "${G}${B}All checks behaved as expected.${N}"
else
    say "${R}${B}$failures check(s) did not behave as expected.${N}"
fi
say "Full logs: ${LOG#$ROOT/}/"
((failures == 0))
