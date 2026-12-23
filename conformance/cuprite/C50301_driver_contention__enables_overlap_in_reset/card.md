Status: current

Rule: E3 (7.5, decision N14-L904): in `firmware_absent` a program-driven enable has the level its pull and facet `reset` give. Two enables that both rest at the enabling level are `C50301 driver_contention` before any firmware runs.

Refused, `C50301 driver_contention`: `net oe_a: push_pull { pa.o, b1.oe }` and `net oe_b: push_pull { pb.o, b2.oe }` with `pa` and `pb` both resting low (src/board.cup)

Accepted: `pb` is a part whose output rests high (`fx_out_hi`); the enables are then disjoint at reset and the running overlap is `unproved: program_select(oe_a)` (card `program_enable_unproved`).
