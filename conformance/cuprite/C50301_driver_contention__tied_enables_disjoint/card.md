Status: current

Rule: E3 (7.5, decision N14-L904): `cup check` reads the enable of each driver (`logic` `when`) at the case points. Two buffers whose enables are tied to opposite levels are never enabled together, so the net is not contention.

Refused, `C50301 driver_contention`: `ref gnd: ground { j1.gnd, b1.oe, b2.oe }` (src/board.cup), both buffers enabled while `oe` is low

Accepted: `b1.oe` on the ground and `b2.oe` on the rail `v3v3`.
