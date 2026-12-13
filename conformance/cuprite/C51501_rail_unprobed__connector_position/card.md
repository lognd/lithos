Status: current

Rule: E15 (7.5, decision N14-C71): a position of a declared `connector` on a rail counts as a `.pad` probe; a port role does not.

Refused, `C51501 rail_unprobed`: `rail v3v3 from j1.vin { u2.vdd }` (src/board.cup)

Fix: `connector j3: fx_hdr3 { side: .top }` (src/board.cup); `rail v3v3 from j1.vin { u2.vdd, j3.2 }` (src/board.cup); `unused { j3.1, j3.3 }: nc;` (src/board.cup)
