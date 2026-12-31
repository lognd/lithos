Status: current

Rule: What only the board says (7.3): there is one chassis. If each instance had its own, a loop through the metal would not be seen.

Refused, `C53137 board_only_entry_in_module`: `ref chassis: chassis;` in `module inlet()` (src/board.cup)

Fix: the module brings the far pin out, and the board bonds it. (accept side, src/board.cup)
