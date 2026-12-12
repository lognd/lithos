Status: current

Rule: E15: every rail and ground has a probe of class `.pogo` or `.pad` on one declared side.

Refused, `C51501 rail_unprobed`: `rail v3v3 from j1.vin { u2.vdd }` (src/board.cup)

Fix: `testpoint tp_3v3: Probe { net: v3v3, class: .pogo, side: .bottom }` (src/board.cup)
