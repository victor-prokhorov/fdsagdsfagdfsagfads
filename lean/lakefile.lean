import Lake
open Lake DSL

-- Same Aeneas commit as the aeneas binary that generated BinarySearchStandalone.lean
require aeneas from git
  "https://github.com/AeneasVerif/aeneas.git" @ "b434e6e83413c88a359dd15a2068885ccc4744c2" / "backends/lean"

package «binary_search»

@[default_target] lean_lib «BinarySearchStandalone» {}
@[default_target] lean_lib «BinarySearchProofs» {}
