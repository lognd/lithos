Status: current

Rule: E3 (7.5, decision N14-C165): an `arbitrated_by <party>` clause covers the net that states it and no other net; the party owes the proof (7.11).

Refused, `C50301 driver_contention`: `net n: push_pull { c.o, d.o, f.i }` (src/board.cup); net `m` states `arbitrated_by quartzite:sensor_fw` and is not refused

Fix: `net n: push_pull arbitrated_by quartzite:sensor_fw { c.o, d.o, f.i }` (src/board.cup)
