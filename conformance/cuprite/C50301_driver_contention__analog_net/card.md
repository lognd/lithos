Status: current

Rule: E3 on an `analog` net (7.3, decision N14-C92): two members whose facets state an output `drive` model (two op-amp outputs) on one net are contention unless `arbitrated_by` names the party that keeps one disabled; E2 and E8 still do not read the net.

Refused, `C50301 driver_contention`: `net aout: analog { u1.out, u2.out, u3.i, u4.i }` (src/board.cup)

Fix: `net aout: analog { u1.out, u3.i }` and `net bout: analog { u2.out, u4.i }` (src/board.cup)
