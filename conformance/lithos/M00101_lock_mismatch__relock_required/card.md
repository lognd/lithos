M00101 lock_mismatch
A locked revision whose netlist hash changed only through facet rows (or a new `any_of` member) is refused at `check --release`, `export` and `lock` until `lithos derive --relock` is run; it is never accepted silently (cuprite 7.12, Locking).
fix: `lithos derive --relock cuprite:t@a` (model generation, same revision)
