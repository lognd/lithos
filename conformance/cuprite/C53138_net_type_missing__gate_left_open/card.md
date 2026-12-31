Status: current

Rule: The flat board (7.3): a pin alone behind a role in `nc` goes to `nc` with it, but not the gate of a transistor: its net is `safe` without a word (7.5 E2). The net stays, and nobody says its type.

Refused, `C53138 net_type_missing`: `unused { m.on.sig }: nc;`, and the gate alone on `net gate: inherited { on.sig, q.g }` (src/board.cup)

Fix: the board holds the gate at its off level. (accept side, src/board.cup)
