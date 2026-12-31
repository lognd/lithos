Status: current

Rule: Two sides of one wire (7.3, rule a): a required role stands inside in a net or in `unused { .. }: nc;` too. The board connects `d.y.sig` and nothing in `drive` is on it.

Refused, `C50101 unconnected_pin`: `port y: Signal.out;` with no `y.sig` in the module (src/board.cup)

Fix: `net o: push_pull { u.o, y.sig }`. (accept side, src/board.cup)
