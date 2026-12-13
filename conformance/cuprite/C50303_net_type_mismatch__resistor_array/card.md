Status: current

Rule: E3 net type (7.3, decisions N14-C62, N14-C78): an element of a resistor array is a two-terminal resistor on a series path, so the push-pull output behind `rn1` (`p1` to `p8`) makes the far net `push_pull`.

Refused, `C50303 net_type_mismatch`: `net rx_in: open_drain { rn1.p8, c.i }` (src/board.cup)

Fix: `net rx_in: push_pull { rn1.p8, c.i }` (src/board.cup)
