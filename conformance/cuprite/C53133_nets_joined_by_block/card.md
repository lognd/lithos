Status: current

Rule: Two sides of one wire (7.3, rule b): two roles that one net of a module holds stand outside in one net. `link` joins its ports `a` and `b`, so `p` and `q` would be one net under two names.

Refused, `C53133 nets_joined_by_block`: `net q: push_pull { j.b.sig, c1.i }` (src/board.cup)

Fix: `net p: push_pull { u1.o, j.a.sig, j.b.sig, c1.i }` names the one net once. (accept side, src/board.cup)
