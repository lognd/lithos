Status: current

Rule: E11 (v0.5): every pin of one FPGA IO bank shares that bank's VCCIO rail; fixture `fx_fpga` bank 0 has two VCCIO pins, `vccio0_a` and `vccio0_b`.

Refused, `C51101 bank_rule`: `port j2: Power.dc.in { v_oc: 2.4Vdc..=2.6Vdc, i: 0mA..=200mA, transient: none(because: "bench supply, case fixture") }` (src/board.cup); `ref gnd: ground { j1.gnd, j2.gnd, fpga.gnd }` (src/board.cup); `rail v3v3 from j1.vin { fpga.vccio0_a }` (src/board.cup); `rail v2v5 from j2.vin { fpga.vccio0_b }` (src/board.cup); `testpoint tp_2v5: Probe { net: v2v5, class: .pogo, side: .bottom }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, fpga.gnd }` (src/board.cup); `rail v3v3 from j1.vin { fpga.vccio0_a, fpga.vccio0_b }` (src/board.cup)
