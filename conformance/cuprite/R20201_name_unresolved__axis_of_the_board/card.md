Status: current

Rule: Names in a module (7.3): `when` behind a part, `case`, `over` and `in_modes` name an axis or a mode of the board. Every other name in an entry is declared in the module.

Refused, `R20201 name_unresolved`: `part d: fx_led when fitted.yes;` in `lamp`, and a board with no axis `fitted` (src/board.cup)

Fix: `axis fitted: [no, yes];` in the board. (accept side, src/board.cup)
