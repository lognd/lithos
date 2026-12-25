+++
id = "01MAP5WV3Q49RYJZW7VTGEEW8B"
title = "A part file says how a sensor is started, read and converted, and nothing else"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:18Z"
updated = "2026-12-25T08:43:18Z"
idempotency_key = "plan-1-0-H-171"
aliases = ["plan H-171"]
labels = ["1.0", "area-h", "creates:crates/quartzite/quartzite-front/src/facts/part.rs"]
scope = ["crates/quartzite/quartzite-front/src/facts/mod.rs", "examples/quad_fc/pkgs/lib.fc/**", "conformance/quartzite/Q27209*/**", "conformance/quartzite/Q27212*/**", "crates/quartzite/quartzite-front/tests/facts.rs", "crates/quartzite/quartzite-front/src/facts/part.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[links]]
kind = "blocked-by"
target = "01MAP5WSH1BJE9M6QYJWEG7THW"

[[acceptance]]
text = "The files of gyro, barometer, accelerometer and air sensor are read into one record: bus with its limits, start steps with times, identity, modes with their rate, ready pin or flag, data block and map with its error; a part with modes and none written is Q27209 and lists them, an unknown mode Q27212; both cases run."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3; 16.1.

Red test: conformance/quartzite/Q27209_decision_part_mode_missing.

Codes: Q27209 Q27212.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

examples/quad_fc/pkgs/lib.fc/imu_spi.qzp begins with `part x { }`, which the reader refuses today. The seven entries are in H-Q2. ~YMVB7FG (V-036) builds its model from the same record, so no Rust for one part. ~G7FSGXV (C-025) reads the rate of the ready pin.
