Status: current

Rule: E3 (7.5, decisions N14-C62 and N14-C167): a pin whose output is enabled (a member `as gpio.out`) on a `rail` or a `ground` is contention with that supply.

Refused, `C50301 driver_contention`: `rail v3v3 from j1.vin { ld.vdd, m.pb7 as gpio.out }` (src/board.cup)

Fix: `rail v3v3 from j1.vin { ld.vdd, m.pb7 as gpio.in }` (src/board.cup)

Not read: an `fpga_if` port of direction `out` or `inout` on a rail or a ground (the sibling case `fpga_ball_on_rail`; no reader gives a port direction yet).
