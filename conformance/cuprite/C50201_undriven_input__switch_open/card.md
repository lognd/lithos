Status: current

Rule: E2 over the `switch` axis (7.4, decision N14-C63): every obligation holds with a two-terminal switch `open` and `closed`; a button to ground with no pull leaves its net undriven when open.

Refused, `C50201 undriven_input`: `net btn: open_drain { u2.pa0 as gpio.in, sw1.p1 }` (src/board.cup)

Fix: `part r_pu: generic.resistor { r: 10kohm +/- 1%, size: 0402 } source "case fixture"` (src/board.cup); `rail v3v3 from j1.vin { u2.vdd, r_pu.p1 }` (src/board.cup); `net btn: open_drain { u2.pa0 as gpio.in, sw1.p1, r_pu.p2 }` (src/board.cup)
