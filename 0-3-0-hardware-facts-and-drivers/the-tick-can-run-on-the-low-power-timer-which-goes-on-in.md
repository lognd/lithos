+++
id = "01MAP5X1P3ZJ7G5ZHSJR9FDP7Y"
title = "The tick can run on the low-power timer, which goes on in stop mode"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:25Z"
updated = "2026-12-25T08:43:25Z"
idempotency_key = "plan-1-0-H-135"
aliases = ["plan H-135"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WFZ2F6KD06ZWNNTG934S"

[[links]]
kind = "blocked-by"
target = "01MAP5WXXPRHFRE3F8BGGP0138"

[[links]]
kind = "blocked-by"
target = "01MAP5WYV8PZV7SQWW1K7PM7GZ"

[[acceptance]]
text = "`tick: periodic(board.lptim1, at: 1kHz +/- 8%)` on the LSI gives a reload of 31 and 0.94 to 1.09 ms, which the report prints; an interval that no reload meets at both ends of the band is refused with the nearest one; a change of the reload is awaited by its flag; the counter is read twice until both readings agree."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 20.4; 20.6.

Red test: quartzite-mid::runtime::a_tick_on_lptim1_has_a_reload_for_the_whole_band.

Registers: CFGR, CR, ARR, ISR, ICR, IER of LPTIM1 on a clock of its own, chosen in RCC_CCIPR. grow_node sleeps on this tick (~0PZ0V4R (C-122), ~Y68Z158 (C-123)): it is the wake timer, no RTC. With a crystal of 32,768 Hz only 128, 256, 512 and 1,024 Hz are exact.
