Status: current

Rule: Facet rule (7.3, `rail_groups`): the supply pins of one rail group are powered together in every case; fixture `fx_mcu_rg` groups `vdd` and `vdda`, and two externally removable ports let one be `off` while the other is `on`.

Refused, `C52101 supply_group_split`: `port j2: Power.dc.in { v_oc: 3.2Vdc..=3.4Vdc, i: 0mA..=50mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup); `ref gnd: ground { j1.gnd, j2.gnd, u2.gnd }` (src/board.cup); `rail v3v3 from j1.vin { u2.vdd }` (src/board.cup); `rail v3v3a from j2.vin { u2.vdda }` (src/board.cup); `testpoint tp_3v3a: Probe { net: v3v3a, class: .pogo, side: .bottom }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, u2.gnd }` (src/board.cup); `rail v3v3 from j1.vin { u2.vdd, u2.vdda }` (src/board.cup)
