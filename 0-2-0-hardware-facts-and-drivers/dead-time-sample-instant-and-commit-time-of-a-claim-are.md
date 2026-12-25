+++
id = "01MAP5WPK7K5GR1J14G6KRF415"
title = "Dead time, sample instant and commit time of a claim are numbers that other checks read"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:14Z"
updated = "2026-12-25T08:43:14Z"
idempotency_key = "plan-1-0-H-131"
aliases = ["plan H-131"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/pwm.rs", "crates/quartzite/qz/src/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WFZ2F6KD06ZWNNTG934S"

[[acceptance]]
text = "For bldc_esc the record of the program has for each channel pair the dead time of the chosen code at both ends of the clock band, for each triggered channel the time from the valley to the end of its sample, and the longest time from a duty write to its effect; the report prints the same numbers."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 5.1a.

Red test: quartzite-front::pwm::the_dead_time_is_a_number_at_both_ends_of_the_clock.

`solve_dead` in items/pwm.rs finds the value and only prints it. ~Q0XTVRS (U-092) compares it with `dead_time_min`, ~1D88VVZ (U-094) reads the sample instant. The second channel of a group is sampled one conversion after the first: count it.
