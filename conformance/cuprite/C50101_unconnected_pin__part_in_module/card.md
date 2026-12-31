Status: current

Rule: The flat board (7.3): every row of 7.5 reads it. The part `c` inside `ch` is the part `ch.c` of the board, and its pin `vdd` is in no net.

Refused, `C50101 unconnected_pin`: `part c: fx_in_g;` with `vdd` in no net (src/board.cup)

Fix: `rail v from sup.vin { c.vdd }`. (accept side, src/board.cup)
