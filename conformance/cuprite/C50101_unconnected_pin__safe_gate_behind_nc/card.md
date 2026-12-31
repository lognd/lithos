Status: current

Rule: The flat board (7.3): behind a role in `nc` the net inside stays when a side asks something of it. The gate of `m.q` must be low before firmware runs, and nothing holds it: it is a net with one pin, which E1 refuses. It does not go to `nc`.

Refused, `C50101 unconnected_pin`: `unused { m.on.sig }: nc;` over `net gate: inherited { on.sig, q.g } safe(off: low);` (src/board.cup)

Fix: drive the port. (accept side, src/board.cup)
