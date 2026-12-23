Status: current

Rule: E10 (7.5, decisions N14-L909, N14-L910): the 7-bit address of an I2C target is `addr` plus the weight of each `strap` pin held high. `fx_i2c_t4` is `{ addr: 0x40, strap: { a0: 1, a1: 2 } }`; with `a0` low and `a1` high it answers at 0x42, the fixed address of `fx_i2c_t42`.

Refused, `C51001 bus_conflict`: `ref gnd: ground { j1.gnd, r_a0.p2 }` and `rail v3v3 from j1.vin { r_sda.p1, r_scl.p1, r_a1.p2 }` (src/board.cup), so `u3` and `u4` share 0x42.

Fix: `rail v3v3 from j1.vin { r_sda.p1, r_scl.p1, r_a0.p2, r_a1.p2 }` (src/board.cup), so `u3` answers at 0x43.
