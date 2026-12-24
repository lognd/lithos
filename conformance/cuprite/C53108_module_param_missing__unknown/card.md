Status: current

Rule: Elaboration (7.3, 7.5, decision N14-M245): an instance gives every parameter of its module once. An argument the module has no parameter for is refused.

Refused, `C53108 module_param_missing`: `inst f1 = rc(r_val: .., r_max: 20kohm);` (src/board.cup)

Fix: take out `r_max` (src/board.cup)
