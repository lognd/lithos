Status: current

Rule: Elaboration (7.3, 7.5, decision N14-M245): an instance gives every parameter of its module once. A parameter given twice is refused.

Refused, `C53108 module_param_missing`: `inst f1 = rc(r_val: .., r_val: ..);` (src/board.cup)

Fix: give `r_val` once (src/board.cup)
