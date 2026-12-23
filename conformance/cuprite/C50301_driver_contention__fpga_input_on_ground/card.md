Status: current; read by `lithos check` (the carry), not by `cup check` (decision N14-L900)

Rule: E3 (7.5, 7.6, decision N14-L900): direction is carried only (`Interface@1.dir`). An `fpga_if` port of direction `in` on a ground ball drives nothing and is accepted; direction `out` there is contention. `cup check` reads no carry and sets `join:E3_fpga_port_direction`.

Refused, `C50301 driver_contention`: `ref gnd: ground { j1.gnd, fpga.gnd, fpga.b0_1, fpga_if.sense0 }` with `dir = "out"` (carries/carries.toml)

Accepted: the same board with `dir = "in"`.
