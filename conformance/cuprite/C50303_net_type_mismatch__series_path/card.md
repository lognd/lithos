Status: current

Rule: E3 net type (7.3, decision N14-C62): a net's type is that of its strongest driver found on the net or along a series path; a push-pull output behind a series resistor makes the far net `push_pull`.

Refused, `C50303 net_type_mismatch`: `net rx_in: open_drain { r1.p2, c.i }` (src/board.cup)

Fix: `net rx_in: push_pull { r1.p2, c.i }` (src/board.cup)
