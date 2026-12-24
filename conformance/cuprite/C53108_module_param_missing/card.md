Status: current

Rule: Elaboration (7.3, 7.5, decision N14-M245): a module has no parameter defaults; an instance gives every parameter of its module once. A parameter missing, unknown or given twice is refused. The variants `__unknown` and `__twice` hold the other two.

Refused, `C53108 module_param_missing`: `inst f1 = rc();` (src/board.cup)

Fix: `inst f1 = rc(r_val: 10kohm +/- 1% ~ norm(3sigma));` (src/board.cup)
