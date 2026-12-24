Status: current

Rule: Names (7.3, decision N14-M243): in one scope, a board or a module, every parameter, port, part, net, rail, reference and instance has its own name. A name written twice is refused and both lines are named. The same name in two modules is fine.

Refused, `C53126 block_name_taken`: `net r_load: analog { .. }` on line 12 after `part r_load: ..` on line 8 (src/board.cup)

Fix: give the net its own name, `net sw: analog { .. }` (src/board.cup)
