Status: current

Rule: E4: every `power_in` pin sits on a rail.

Refused, `C50402 power_in_unrailed`: `part r1: generic.resistor { r: 10ohm +/- 1% ~ norm(3sigma), size: 0603 }` (src/board.cup); `rail v3v3 from j1.vin { r1.p1 }` (src/board.cup); `net vl: analog { r1.p2, ld.vdd }` (src/board.cup)

Fix: `rail v3v3 from j1.vin { ld.vdd }` (src/board.cup)
