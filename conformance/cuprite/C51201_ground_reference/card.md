Status: current

Rule: E12: no net references two grounds without a `net_tie` or `bond`.

Refused, `C51201 ground_reference`: `ground gnd { j1.gnd, a.gnd }` (src/board.cup); `ground agnd { b.gnd }` (src/board.cup); `testpoint tp_agnd: Probe { net: agnd, class: .pogo, side: .bottom }` (src/board.cup)

Fix: `ground gnd { j1.gnd, a.gnd, b.gnd }` (src/board.cup)
