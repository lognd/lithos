+++
id = "01MAP51NTYF3624SX2SQQZ9RJX"
title = "A duty that is written without the moment at which it counts is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:28Z"
updated = "2026-12-25T08:28:28Z"
idempotency_key = "plan-1-0-V-090"
aliases = ["plan V-090"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/items/duty.rs", "crates/quartzite/quartzite-mid/src/body/duty.rs", "conformance/quartzite/T20202_commit_point_missing/**"]

[[acceptance]]
text = "`ph_a.duty(d);` is T20202 at 3:5 with the channel and the words `commit at tim1.update`. The same change in examples/fade gives the same code; both sides of the case pass."
bound = false
+++

Part of: The controllers of the reference programs are checked where they are written.

Rules: 20.1; 5.1a.

Red test: conformance/quartzite/T20202_commit_point_missing.

Codes: T20202.

Seen on main in fade: `the method .duty(..) on a Pin[Output]` is not built, exit 3. That sentence is wrong twice: the parameter is a Pwm, and the method exists.
