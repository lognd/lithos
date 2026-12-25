+++
id = "01MAP5189WESFH2WQH7N1P73EB"
title = "The report gives the time from a fault to the open bridge, counted in the image"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:28:14Z"
updated = "2026-12-25T08:45:44Z"
idempotency_key = "plan-1-0-E-132"
aliases = ["plan E-132"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZDRT3NP6K7EHBC21BZGM"

[[links]]
kind = "blocked-by"
target = "01MAP513SBVMRSFZPN111R8MK9"

[[links]]
kind = "blocked-by"
target = "01MAP5WQ76303H0DCQ5VTSJ6Y1"

[[acceptance]]
text = "For bldc_esc the report prints entry of the exception + cycles of the path to its last break store + latency of the break, each with its source, and the sum; one more instruction in front of that store raises the number."
bound = false
+++

Part of: The bridge of the motor is off in a proved time after any fault.

Rules: 23.5.

Red test: qz::report::the_time_from_a_fault_to_the_open_bridge_is_counted_in_the_image.

23.5 case (a), CANON K37. The count comes from the bytes of the image. The comparison with the board (C53807) and the case of the watchdog are a ticket of area U, which reads this number. Add the longest time that an erase of the flash holds the core up, when the code of the path lies in that flash.
