+++
id = "01MAP5WQGZEMBTH6197DJTX4GD"
title = "The JSON of `qz check` lists each claimed block with its pins and its settings"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:15Z"
updated = "2026-12-25T08:43:15Z"
idempotency_key = "plan-1-0-H-107"
aliases = ["plan H-107"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WHH1ZF3BMKH05M4G49PY"

[[acceptance]]
text = "For hello the JSON has one object with block `usart2`, pins pa2 and pa3, speed 115200 and frame 8N1; each claim of bldc_esc has its object with the same field names as the claim keys; the order is that of the file, and two runs give the same bytes."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 27.4a.

Red test: qz::report::the_json_names_speed_and_frame_of_a_port.

~9K0J4EQ (D-044) (`lithos console`) reads speed and frame, ~Z478ZX3 (D-053) (`lithos show pins`) the pins. Print the driver record of ~HH5CWW9 (H-101), do not build a second list.
