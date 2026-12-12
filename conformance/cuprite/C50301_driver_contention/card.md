Status: current

Rule: E3: no two drivers on one net can be enabled at differing levels unless the net states `arbitrated_by <party>`.

Refused, `C50301 driver_contention`: `part b: generic.gpio_out;` (src/board.cup); `net n: push_pull { a.o, b.o, c.i }` (src/board.cup)

Fix: `net n: push_pull { a.o, c.i }` (src/board.cup)
