+++
id = "01MAP5X8R3RZGTB683C2Y6GMN7"
title = "A stepper gets counted pulses at a rate that a task sets, without a short or a missing pulse"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:32Z"
updated = "2026-12-25T08:43:32Z"
idempotency_key = "plan-1-0-H-136"
aliases = ["plan H-136"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/items/steps.rs", "creates:crates/quartzite/quartzite-mid/src/steps.rs"]
scope = ["crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/quartzite-front/src/items/steps.rs", "crates/quartzite/quartzite-mid/src/steps.rs"]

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
text = "`board.tim1.steps(out: board.spindle_step, rate: 50Hz..=8kHz)` gives a handle; `s.rate(r)` counts from the end of the running pulse, `s.stop_after(n)` ends after exactly n pulses, `s.done()` gives the pulses made; no pulse and no gap is shorter than the driver on the board asks; a rate outside the range is refused or clamped as `duty` does it."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 5.1a; 22.2.

Red test: quartzite-mid::body::four_hundred_steps_are_four_hundred_pulses.

Rulings: H-Q12 (docs/spec/quartzite/1.0/RULINGS.md).

Timers 1 and 3 of the ATmega32U4 with ICRn as top and OCRnA for the pulse width, prescaler 8: top 249 for 8 kHz, 39,999 for 50 Hz. One interrupt for each step counts and loads the next top. 5 turns a second at 1,600 steps are 8 kHz (~AYJV4Y1 (U-233), ~Q0YH1AW (D-152)).
