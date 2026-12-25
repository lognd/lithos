+++
id = "01MAP51EADWMTPJYR5JTH8AAMM"
title = "A board row that the firmware must answer is closed by a check of qz, or it is open by name"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:21Z"
updated = "2026-12-25T08:28:21Z"
idempotency_key = "plan-1-0-V-079"
aliases = ["plan V-079"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/rows.rs"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/src/claims.rs", "crates/quartzite/qz/tests/rows.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNN2TS0CWFTS2B5K7YFF"

[[links]]
kind = "blocked-by"
target = "01MAP4ZY752FPP575GXDZV0075"

[[links]]
kind = "blocked-by"
target = "01MAP511CY76NHM7XNWVZPQ424"

[[links]]
kind = "blocked-by"
target = "01MAP512Y046TN5H5E9NTHZZ3P"

[[links]]
kind = "blocked-by"
target = "01MAP5189WESFH2WQH7N1P73EB"

[[acceptance]]
text = "The row `hard_fault .. within 8ms` of esc_a is proved from break path and panic time of esc, with both numbers in the report. A board row that names esc and that nothing in esc answers is an open row, and its line says which test or check would close it."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4; lithos 4.6.

Red test: qz::rows::the_row_hard_fault_is_proved_with_its_two_numbers.

Rulings: V-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

duty_max of i_a and i_b is answered by the clamp of std.pwm3, dead_time by the solved timer value, hard_fault by break and panic. phase_limit and vbus_clamp are answered by tests (V-Q8).
