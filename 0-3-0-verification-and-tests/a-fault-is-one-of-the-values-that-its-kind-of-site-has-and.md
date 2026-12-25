+++
id = "01MAP52WQ66K7MJZABFJ8HZH2B"
title = "A fault is one of the values that its kind of site has, and starts and ends on time"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:08Z"
updated = "2026-12-25T08:29:08Z"
idempotency_key = "plan-1-0-V-049"
aliases = ["plan V-049"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/fault.rs", "creates:crates/quartzite/quartzite-world/tests/fault.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "conformance/lithos/T20101_fault_not_in_class/**", "crates/quartzite/quartzite-world/src/fault.rs", "crates/quartzite/quartzite-world/tests/fault.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP524Y93M63B028NE55AA11"

[[links]]
kind = "blocked-by"
target = "01MAP52PYMNFGFYPWFEJB96A76"

[[links]]
kind = "blocked-by"
target = "01MAP52SHKQC2F9JZHX90ASC2N"

[[acceptance]]
text = "`fault board.sda1: stuck_low at 20ms for 20ms`, `fault board.imu: absent`, `fault board.gps: silent at 1s` and `fault board: power_cut at 2s for 100ms` act on the model. `fault board.led: absent` is T20101 at `absent` and names the values that a net has."
bound = false
+++

Part of: Tests of flight and field programs speak of sensors, faults and whole functions.

Rules: 28.3; lithos 11.4.

Red test: conformance/lithos/T20101_fault_not_in_class.

Codes: T20101.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

A fault acts on levels, parts or power of the model, never on the driver. A power cut keeps flash, loses RAM and sets the reset cause. Two faults on one site at the same time are refused (V-Q2).
