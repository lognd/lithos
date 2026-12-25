+++
id = "01MAP52PC220FFSZ8AS5W2TK95"
title = "`std.control.lowpass(x, cfg, &mut st)` is a low-pass of first order with a cut-off in hertz"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:02Z"
updated = "2026-12-25T08:29:02Z"
idempotency_key = "plan-1-0-D-164"
aliases = ["plan D-164"]
labels = ["1.0", "area-d", "creates:packages/std.control/**", "creates:tools/std_reference.py"]
scope = ["packages/std.control/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP50YX59ZZHSY2753YS32HC"

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[acceptance]]
text = "10,000 random steps equal the difference equation in exact fractions with one rounding each. After a step of the input the output is at 63 percent one time constant later. A cut-off above half the sample rate stops the build at the call."
bound = false
+++

Part of: std.control is written in quartzite, and each function gives the numbers of its law.

Rules: quartzite 34.3.

Red test: packages/std.control/tests/lowpass.qz.

y += (x - y) * k, k = 1 - exp(-2 pi f ts), rounded once at build time. With a small k the output stops short of the input by up to half a step over k: keep the state with more fraction bits and say so in the `///` text.
