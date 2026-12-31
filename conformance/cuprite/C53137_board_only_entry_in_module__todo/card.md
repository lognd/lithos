Status: current

Rule: What only the board says (7.3): `todo;` makes the whole board a stub, on which no row of 7.5 runs. A module cannot switch the checks of the board off.

Refused, `C53137 board_only_entry_in_module`: `todo;` in `module drive()` (src/board.cup)

Fix: finish the module, or write `todo;` in the board. (accept side, src/board.cup)
