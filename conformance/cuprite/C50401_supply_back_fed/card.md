Status: current

Rule: E4: every power net has exactly one source; a rail fed from two sources is refused in v0 (multi-source rails are v0.5, CU-N1).

Refused, `C50401 supply_back_fed`: `port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup); `ref gnd: ground { j1.gnd, j2.gnd, ld.gnd }` (src/board.cup); `rail v3v3 from j1.vin { j2.vin, ld.vdd }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, ld.gnd }` (src/board.cup); `rail v3v3 from j1.vin { ld.vdd }` (src/board.cup)
