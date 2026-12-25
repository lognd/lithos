+++
id = "01MAP5WWCWDCG6B86S70MDPQHF"
title = "A part that does not answer with its identity reads as an error, and the program goes on"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:20Z"
updated = "2026-12-25T08:43:20Z"
idempotency_key = "plan-1-0-H-172"
aliases = ["plan H-172"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-mid/src/part.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs", "crates/quartzite/quartzite-mid/src/part.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP5WJRGMS96N18YJNMDV7FN"

[[links]]
kind = "blocked-by"
target = "01MAP5WV3Q49RYJZW7VTGEEW8B"

[[links]]
kind = "blocked-by"
target = "01MAP5WVE97WVXGF5GHYV9YHZT"

[[acceptance]]
text = "The start waits, resets, reads the identity and writes the mode of each claimed part, and reads each written register back; with a wrong identity every `gyro.read()` is `error.NoDevice` and the other tasks run; `gyro.start()` in a task does the same steps again; the waits of parts run side by side: 15, 2 and 30 ms need 30 ms."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3.

Red test: quartzite-mid::runtime::a_part_with_a_wrong_identity_gives_no_device.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

No `on .init_error` and no settling in the background: who reads too early gets `none`. The time from power-up counts from the start of the core. The waits enter the sum of ~NMDV7FN (H-232) and with it the startup window of the watchdog.
