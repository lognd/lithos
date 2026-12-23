Status: current

Rule: E3 (7.5, decision N14-L904): two drivers whose enables are tied to levels that enable both at once are `C50301 driver_contention`; the refusal is at the second driver.

Refused, `C50301 driver_contention`: `ref gnd: ground { j1.gnd, b1.oe, b2.oe }` (src/board.cup)

Fix: tie `b2.oe` to the rail, or state `arbitrated_by <party>` on the net (the party owes the proof).
