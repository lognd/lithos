Status: current

Rule: Instances (7.3, decision N14-M247): a member that names an instance and then a word that is no port of it is refused. `c` is a part inside `ch`, not a port of it. The message says what the instance offers and prints no edit.

Refused, `C53135 reach_into_block`: `net d: push_pull { u1.o, ch.c.i }` (src/board.cup)

Fix: connect through a port of the instance, `ch.din.sig` (src/board.cup). That accept needs a port role as a net member, which is not built: see `_pending/C53135_reach_into_block__port_role/`. The accept here places the instance and leaves the net to `u1.o`.
