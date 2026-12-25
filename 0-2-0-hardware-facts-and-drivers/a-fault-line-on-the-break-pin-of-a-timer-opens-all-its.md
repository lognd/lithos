+++
id = "01MAP5WQTSHTTT8HWR9SZMF08G"
title = "A fault line on the break pin of a timer opens all its outputs without the core"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:15Z"
updated = "2026-12-25T08:43:15Z"
idempotency_key = "plan-1-0-H-132"
aliases = ["plan H-132"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-mid/src/pwm.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/qz/tests/pwm_cases.rs", "examples/bldc_esc/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WHH1ZF3BMKH05M4G49PY"

[[links]]
kind = "blocked-by"
target = "01MAP5WPXED1GBKR1YAFR3XM4Z"

[[acceptance]]
text = "With the fault net of the gate driver bound `as tim1.bkin active_low` a claim with `break: .outputs_disabled` sets polarity, filter and enable of that input; a low level clears MOE, `pwm.tripped()` reads true, and the outputs stay off until the program calls `pwm.enable()` with the line high; without such a net the report says that no line is watched."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 5.1a; 23.5; C-Q6.

Red test: qz::pwm_cases::a_low_fault_line_clears_moe.

Rulings: H-Q13 (docs/spec/quartzite/1.0/RULINGS.md).

Registers: BDTR.BKE BKP BKF AOE, AF1.BKINE, SR.BIF. AOE stays 0, or the outputs come back by themselves. ~N4FBKSY (V-022) pulls this line low and needs nFAULT on a break pin of esc_a (pb12 is free): tell ~0CREYX6 (U-214), which redraws that board.
