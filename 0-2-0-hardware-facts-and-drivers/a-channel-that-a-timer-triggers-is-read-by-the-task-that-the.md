+++
id = "01MAP5WR4M67KGTFS59ZZC29P1"
title = "A channel that a timer triggers is read by the task that the end of conversion starts"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WP3VV717KTNCEYG42HZ0"
reporter = "logandapp"
created = "2026-12-25T08:43:15Z"
updated = "2026-12-25T08:43:15Z"
idempotency_key = "plan-1-0-H-155"
aliases = ["plan H-155"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/sensors.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q31105*/**", "crates/quartzite/qz/tests/pwm_cases.rs"]

[[acceptance]]
text = "`ia.read()` in a task that runs `every 1ms` is Q31105 at the read and names the arrow `adc1.eos -> run ..` that would be right; the task on that arrow reads the values of this release only; both cases run on both sides, and no answer `not built` carries the text `Q31105` any more."
bound = false
+++

Part of: A converter gives readings whose bound holds, at the instant that the program names.

Rules: 12.1; 22.2.

Red test: conformance/quartzite/Q31105_routed_channel_read_without_stream.

Codes: Q31105.

sensors.rs of quartzite-mid prints the number inside a `not built` text. The rule keeps a task from reading one half of an old group and one of a new. A free-running converter may be read from anywhere.
