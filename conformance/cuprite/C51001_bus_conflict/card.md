Status: current

Rule: E10: no two targets of one I2C bus share an address derived from their `strap` nets; fixture `fx_i2c_t2` is `{ addr: 0x28, strap: { a0: 1 } }`, so two `a0` pulled to `gnd` collide at 0x28.

Refused, `C51001 bus_conflict`: `ref gnd: ground { j1.gnd, r_a3.p2, r_a4.p2 }` (src/board.cup); `rail v3v3 from j1.vin { r_sda.p1, r_scl.p1 }` (src/board.cup)

Fix: `ref gnd: ground { j1.gnd, r_a3.p2 }` (src/board.cup); `rail v3v3 from j1.vin { r_sda.p1, r_scl.p1, r_a4.p2 }` (src/board.cup)
