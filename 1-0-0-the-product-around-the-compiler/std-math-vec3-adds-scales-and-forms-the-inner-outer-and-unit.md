+++
id = "01MAP54W15VB8RVXH47B7C7865"
title = "`std.math.vec3` adds, scales, and forms the inner, outer and unit vector with units kept"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:13Z"
updated = "2026-12-25T08:30:13Z"
idempotency_key = "plan-1-0-D-185"
aliases = ["plan D-185"]
labels = ["1.0", "area-d", "creates:packages/std.math/**", "creates:tools/std_reference.py"]
scope = ["packages/std.math/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[links]]
kind = "blocked-by"
target = "01MAP52HC8TAMVQ6R9BVZBRT53"

[[acceptance]]
text = "The inner product of two accelerations has the unit m^2/s^4, a unit vector has none and is an error for a vector shorter than the stated least length. 10,000 random vectors equal a reference in double precision within the stated error."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: quartzite 14.1.

Red test: packages/std.math/tests/vec3.qz.

Ruled for M5: a layout with functions, no new rule for types.
