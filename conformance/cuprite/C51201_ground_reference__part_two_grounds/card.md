Status: current

Rule: E12 (7.5, decision N14-L508): a net reaches the ground of each ref that holds a `ground` pin of a part with a member on the net. A part whose own grounds sit in two unbonded refs refuses every net it is on (an isolated part needs the bond it states).

Refused, `C51201 ground_reference`: `net n: push_pull { u5.a, b.i }`; `u5.gnd1` is in `gnd` and `u5.gnd2` in `gnd_iso` (src/board.cup)

Fix: `bond gnd -> gnd_iso at u5;` (src/board.cup)
