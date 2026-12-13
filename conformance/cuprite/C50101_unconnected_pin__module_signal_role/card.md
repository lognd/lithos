Status: current

Rule: E1 (7.3, 7.6, decisions N14-C75, N14-C85): a `Signal` port has the one role `sig`; an instance's `ch.din.sig` is a member of a parent net, else it is an unconnected pin.

Refused, `C50101 unconnected_pin`: `inst ch = chan();` (src/board.cup)

Fix: `net d: push_pull { u1.o, ch.din.sig }` (src/board.cup)
