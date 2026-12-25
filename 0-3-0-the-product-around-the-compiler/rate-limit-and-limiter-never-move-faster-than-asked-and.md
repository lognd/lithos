+++
id = "01MAP5298Z4CW16HWNWB0WSAXM"
title = "`rate_limit` and `limiter` never move faster than asked and never leave their range"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:28:48Z"
updated = "2026-12-25T08:28:48Z"
idempotency_key = "plan-1-0-D-165"
aliases = ["plan D-165"]
labels = ["1.0", "area-d", "creates:packages/std.control/**", "creates:tools/std_reference.py"]
scope = ["packages/std.control/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[acceptance]]
text = "100,000 random steps of each equal the law of 4.12 in exact fractions. No two outputs in a row differ by more than rate times period. An override wins at once and stays in the range; without one the output goes on from there."
bound = false
+++

Part of: std.control is written in quartzite, and each function gives the numbers of its law.

Rules: lithos 4.12.

Red test: packages/std.control/tests/ramps.qz.

`rate_limit(x, cfg, &mut st)` with `RateCfg(up: 50[A/s], down: 100[A/s])`, in the form of lowpass and pid. 4.12 and 10.2 hide the state in the static on the left side, which needs a rule of its own. A step below one unit is Q26506 (area V).
