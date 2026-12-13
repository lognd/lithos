Status: current

Rule: Net authoring, v0.5 (7.21 row (1), 7.3a `series_part`, decision N14-C15): a polar part in a `series` line names its pins in order (`-> d1(a, k) ->`); a polar part written bare is `C53112 series_part_not_two_terminal` (note `polar`), since the order of fields in a facet record never carries meaning. The case pins cuprite tier 0.5 (`lithos.toml` in both workspaces).

Refused, `C53112 series_part_not_two_terminal`: `series v3v3 -> d1 -> mid -> r2 -> gnd;` (src/board.cup)

Fix: `series v3v3 -> d1(a, k) -> mid -> r2 -> gnd;` (src/board.cup)
