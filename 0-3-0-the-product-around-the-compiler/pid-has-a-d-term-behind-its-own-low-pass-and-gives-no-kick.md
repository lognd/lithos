+++
id = "01MAP52T4HW0V8RVQNW45X4V9H"
title = "`pid` has a D term behind its own low-pass and gives no kick at the first step"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:05Z"
updated = "2026-12-25T08:29:05Z"
idempotency_key = "plan-1-0-D-163"
aliases = ["plan D-163"]
labels = ["1.0", "area-d", "creates:packages/std.control/**", "creates:tools/std_reference.py"]
scope = ["packages/std.control/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP52JW79930VQ14HJBEX0RG"

[[links]]
kind = "blocked-by"
target = "01MAP52PC220FFSZ8AS5W2TK95"

[[acceptance]]
text = "For 20 settings and 10,000 random steps each, output and state equal the law of 4.12 in exact fractions with its four roundings. The first step after `.zero`, and after each reset of the state, has no D share."
bound = false
+++

Part of: std.control is written in quartzite, and each function gives the numbers of its law.

Rules: lithos 4.12 steps 1 to 8.

Red test: packages/std.control/tests/pid_d.qz.

`primed` of the state is there for this and is read by nothing today. The filter is that of ~5W2TK95 (D-164). Needed by the rate loops of quad_fc.
