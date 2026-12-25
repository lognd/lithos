+++
id = "01MAP52HC8TAMVQ6R9BVZBRT53"
title = "`std.math` gives sin, cos, atan2, asin and sqrt of an `f32` within an error that it states"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:28:56Z"
updated = "2026-12-25T08:28:56Z"
idempotency_key = "plan-1-0-D-183"
aliases = ["plan D-183"]
labels = ["1.0", "area-d", "creates:packages/std.math/**", "creates:tools/std_reference.py"]
scope = ["packages/std.math/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP526EQ1C4XYWKPPJDK31V0"

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[links]]
kind = "blocked-by"
target = "01MAP52A4Q99A08SCGNR9QTXJR"

[[links]]
kind = "blocked-by"
target = "01MAP52DF220KY5VKM4WQJXB43"

[[links]]
kind = "blocked-by"
target = "01MAP52DR9FAF91TFJ4ZSQN0R9"

[[acceptance]]
text = "A nightly sweep over every `f32` for sqrt, over -4 pi to 4 pi for sin and cos and over ten million pairs for atan2 finds no error above the bound in the `///` text. The axes and both zeros of atan2 stand in the table. No C library is linked."
bound = false
+++

Part of: Tables, check sums, elementary functions, numbers from text and rotations come from std.

Rules: lithos 4.12 std.math; quartzite 9.1.

Red test: packages/std.math/tests/elementary.qz.

Takes the place of ticket N-060, which wanted it in Rust: the ruling puts the sources of std here. body/model.rs has the sine polynomial for `rot2<u16>` as a pattern. sqrt is one instruction on the M4F.
