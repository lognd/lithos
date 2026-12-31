Status: current

Rule: A pin stands in one place (7.3): one net, rail or reference, or `unused { .. }: nc;`. Today `cup` stops here as not built.

Refused, `C53146 pin_in_two_nets`: `unused { u1.o }: nc;` beside `net s: push_pull { u1.o, c1.i }` (src/board.cup)

Fix: leave one of the two out. (accept side, src/board.cup)
