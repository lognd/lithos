Status: current

Rule: What only the board says (7.3): `power_mode` speaks of the whole board. The board names a part inside by its path, `power_mode run { d.u: .. }`.

Refused, `C53137 board_only_entry_in_module`: `power_mode run;` in `module drive()` (src/board.cup)

Fix: leave it out of the module. (accept side, src/board.cup)
