+++
id = "01MAP52Y5T094BF1K3V3W6GYAJ"
title = "`clarke_park`, `inv_park` and `svm` take any scale of current and voltage"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:10Z"
updated = "2026-12-25T08:29:10Z"
idempotency_key = "plan-1-0-D-166"
aliases = ["plan D-166"]
labels = ["1.0", "area-d", "creates:packages/std.control/**", "creates:tools/std_reference.py"]
scope = ["packages/std.control/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[acceptance]]
text = "For all 65,536 angles, five amplitudes and two scales each output lies within one step of the exact value, and forward and back gives the input within two steps. The vectors of helpers_vector_01.json pass, or the reference makes them anew and the commit says what changed."
bound = false
+++

Part of: std.control is written in quartzite, and each function gives the numbers of its law.

Rules: lithos 14.5.4.

Red test: packages/std.control/tests/transforms.qz.

The bodies stand in prelude.qz of the motor with `fixed<i16, 11>` in every line; decl.rs binds the three names to this one type. `svm(v, bus)` takes the nominal bus. One rounding for each result asks for 1/sqrt(3) with some 20 fraction bits.
