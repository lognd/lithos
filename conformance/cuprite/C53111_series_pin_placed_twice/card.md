Status: current

Rule: Net authoring, v0.5 (7.21 row (1), 7.3a `series_decl`, decision N14-C15): a `series` line places a non-polar two-terminal part's first pin on the net to its left and its second on the net to its right; a pin placed both by a `series` line and by a member list is `C53111 series_pin_placed_twice`. The case pins cuprite tier 0.5 (`lithos.toml` in both workspaces); every two-terminal part is in the `series` line, so no `R10321 sugar_core_spelling_refused` report prints.

Refused, `C53111 series_pin_placed_twice`: `net mid: analog { r1.p2, a.i }` (src/board.cup)

Fix: `net mid: analog { a.i }` (src/board.cup)
