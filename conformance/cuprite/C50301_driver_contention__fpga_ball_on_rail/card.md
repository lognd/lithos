Status: current

Rule: E3 (7.5, 7.6, decision N14-C72): an `fpga_if` port of direction `out` bound to a ball that is a member of a rail or ground is contention with that rail.

Refused, `C50301 driver_contention`: `ref gnd: ground { j1.gnd, fpga.gnd, fpga.b0_1, fpga_if.led0 }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, fpga.gnd }` (src/board.cup); `net led: push_pull { fpga_if.led0, fpga.b0_1, a.i }` (src/board.cup)
