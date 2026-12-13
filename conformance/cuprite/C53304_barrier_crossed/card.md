Status: current

Rule: Reference check (7.7): a net, part or bond that joins both sides of a barrier outside its listed parts is refused.

Refused, `C53304 barrier_crossed`: `part r9: generic.resistor { r: 1Mohm +/- 1% ~ norm(3sigma), size: 1206 }` (src/board.cup); `ref gnd: ground { j1.gnd, u5.gnd1, r9.p1 }` (src/board.cup); `ref gnd_iso: ground { j2.gnd, u5.gnd2, r9.p2 }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, u5.gnd1 }` (src/board.cup); `ref gnd_iso: ground { j2.gnd, u5.gnd2 }` (src/board.cup)
