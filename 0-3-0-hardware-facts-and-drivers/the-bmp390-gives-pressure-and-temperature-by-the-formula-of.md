+++
id = "01MAP5X202WW460AGXGVFG5GXA"
title = "The BMP390 gives pressure and temperature by the formula of its data sheet"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:25Z"
updated = "2026-12-25T08:43:25Z"
idempotency_key = "plan-1-0-H-181"
aliases = ["plan H-181"]
labels = ["1.0", "area-h", "creates:packages/std.parts/**", "creates:tools/std_reference.py", "creates:crates/quartzite/qz/tests/std_packages.rs"]
scope = ["packages/std.parts/**", "tools/std_reference.py", "crates/quartzite/qz/tests/std_packages.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP52A4Q99A08SCGNR9QTXJR"

[[links]]
kind = "blocked-by"
target = "01MAP5X0D1GXD63QNE19NW8KWX"

[[acceptance]]
text = "With the calibration bytes and the raw counts of 1,000 points `std.parts.bmp390(raw, cal)` gives pressure within 1 Pa and temperature within 0.01 K of a reference program; the 21 calibration bytes are read once at the start and stay with the part; the reading carries the accuracy of the data sheet as its bound."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 12.3.

Red test: qz::std_packages::the_barometer_agrees_with_the_reference.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Data sheet of the BMP390, appendix with the formula in floating point. The part file gives raw numbers and the calibration block without a map (~9NW8KWX (H-176)). Written in quartzite from the formula, not from the C driver of the maker. For ~9BNJFKW (D-131).
