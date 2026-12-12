Status: current

Rule: Elaboration (7.3, 7.5): a module has no parameter defaults; an instance that omits a parameter is refused.

Refused, `C53108 module_param_missing`: `inst f1 = rc();` (src/board.cup)

Fix: `inst f1 = rc(r_val: 10kohm +/- 1% ~ norm(3sigma));` (src/board.cup)
