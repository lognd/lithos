+++
id = "01MAP5X0D1GXD63QNE19NW8KWX"
title = "A reading of a part has a unit and a bound for each axis, and is new at each read"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:24Z"
updated = "2026-12-25T08:43:24Z"
idempotency_key = "plan-1-0-H-176"
aliases = ["plan H-176"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-mid/src/part.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/sense.rs", "crates/quartzite/quartzite-front/src/types.rs", "conformance/quartzite/Q34809*/**", "crates/quartzite/quartzite-mid/src/part.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP5201SDDB0S9N2S3VXJA8M"

[[links]]
kind = "blocked-by"
target = "01MAP5WWCWDCG6B86S70MDPQHF"

[[acceptance]]
text = "`let m = gyro.read() catch { return; };` gives `m.rate` in deg/s and `m.accel` in m/s^2 for three axes, each with the error of the part file; a read before new data is `none`; a task that reads every 1 ms a part whose mode is slower than 1 kHz is Q34809 with both rates; the case runs."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3; 12.2.

Red test: conformance/quartzite/Q34809_sensor_rate_below_reader.

Codes: Q34809.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Map: counts times scale plus offset, the error as a share plus a constant, all from the file, held as exact fractions while compiling. A field without a map is a plain number (H-181 needs it). Byte order is a fact of the data block.
