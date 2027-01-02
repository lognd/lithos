Status: current

Rule: Switch-node rail (7.3, decisions N14-C64, N14-C77): a converter switch node may hold the cathode of a catch diode whose anode is on a ground; with the anode on a rail the net is no switch node and `from l1.p2` names no source (note `from_not_source`).

Refused, `C50401 supply_back_fed`: `rail v5 from l1.p2 { u1.fb, ld.vdd }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, u1.gnd, ld.gnd, d1.a }` (src/board.cup); `rail v12 from j1.vin { u1.in }` (src/board.cup)
