M00101 lock_mismatch
After `lithos derive --relock` the lock line carries the recomputed netlist hash and the revision is accepted; the refuse side is the stale hash (cuprite 7.12, Locking).
fix: run `lithos derive --relock cuprite:t@a`
