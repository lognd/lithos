Status: current

Rule: E3: an open-drain net has exactly one pull path; zero pulls and two pulls are both refused.

Refused, `C50302 pull_path_count`: `part r_p2: generic.resistor { r: 4.7kohm +/- 1% ~ norm(3sigma), size: 0402 }` (src/board.cup); `rail v3v3 from j1.vin { r_p1.p1, r_p2.p1 }` (src/board.cup); `net n: open_drain { d.o, c.i, r_p1.p2, r_p2.p2 }` (src/board.cup)

Fix: `rail v3v3 from j1.vin { r_p1.p1 }` (src/board.cup); `net n: open_drain { d.o, c.i, r_p1.p2 }` (src/board.cup)
