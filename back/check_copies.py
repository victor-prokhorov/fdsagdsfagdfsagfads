"""Check that the Verus copies contain exactly the code in src/search.rs.

Verus needs annotated copies of the functions, so it can't use search.rs
directly. This compares each copy's body with comments and the loop
annotations (invariant ... decreases ...,) removed. Exits 1 on any drift.
"""
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def body(path, name):
    src = Path(HERE, path).read_text()
    matches = [m.start() for m in re.finditer(rf"\bfn {name}\(", src)]
    if len(matches) != 1:
        sys.exit(f"{path}: expected exactly one `fn {name}(`, found {len(matches)}")
    start = src.index("let mut left", matches[0])
    end = src.index("\n    None\n}", start) + len("\n    None")
    code = re.sub(r"//[^\n]*", "", src[start:end])
    code = re.sub(r"\binvariant\b.*?\bdecreases\b[^,]*,", "", code, flags=re.S)
    return " ".join(code.split())


PAIRS = [
    ("binary_search", "src/search.rs", "src/services.rs"),
    ("binary_search_buggy", "src/search.rs", "verus/binary_search_buggy.rs"),
]

ok = True
for name, shared, copy in PAIRS:
    a, b = body(shared, name), body(copy, name)
    same = a == b
    ok &= same
    print(f"{name}: {copy} {'matches' if same else 'DIFFERS FROM'} {shared}")
    if not same:
        print(f"  {shared}: {a}\n  {copy}: {b}")
sys.exit(0 if ok else 1)
