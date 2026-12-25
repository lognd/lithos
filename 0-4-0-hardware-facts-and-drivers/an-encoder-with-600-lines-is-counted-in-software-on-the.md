+++
id = "01MAP5XB89Q8F0007GAJAPTHE9"
title = "An encoder with 600 lines is counted in software on the edges of one channel, with its direction"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:35Z"
updated = "2026-12-25T08:43:35Z"
idempotency_key = "plan-1-0-H-137"
aliases = ["plan H-137"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/count.rs", "crates/quartzite/quartzite-mid/src/count.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5X84H30Y3DY8QRK5HVD7T"

[[acceptance]]
text = "`board.enc_a.count(dir: board.enc_b, per_rev: 1200, fastest: 6kHz)` on INT0 of the ATmega32U4 adds or takes one at each edge of A by the level of B; `enc.read()` gives the turns as a wide number, read in one piece; 1,200 scripted edges are one turn, and a line that shakes on one edge moves the count by at most one."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 12.1.

Red test: quartzite-mid::body::a_shaking_edge_does_not_count_up.

Rulings: H-Q12 (docs/spec/quartzite/1.0/RULINGS.md).

Both edges of A at 5 turns a second: 6,000 interrupts, 3 percent of the core at 80 clocks each. The handler belongs to the driver: its spacing is `fastest`, no mask. A timer that counts pulses has no direction and adds every shake.
