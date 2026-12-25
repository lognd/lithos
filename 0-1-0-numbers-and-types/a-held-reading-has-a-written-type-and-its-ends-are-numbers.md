+++
id = "01MAP4Z8HWY4GX6CW53DRE0WXS"
title = "A held reading has a written type, and its ends are numbers in any test"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z7WEFRGT0HZ5J31HK596"
reporter = "logandapp"
created = "2026-12-25T08:27:09Z"
updated = "2026-12-25T08:27:09Z"
idempotency_key = "plan-1-0-N-076"
aliases = ["plan N-076"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/sense.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/sense.rs", "crates/quartzite/quartzite-mid/src/body/compare.rs", "crates/quartzite/quartzite-mid/tests/body.rs"]

[[acceptance]]
text = "In adc_batt `let v: mV<u16> +/- auto = batt.read() orelse return;` and `low = v.hi < 3300mV;` with a static `low` build and agree with exact arithmetic at all 4096 counts, though the chain of the board is in volts; `let v: mV<u16> = batt.read() orelse return;` is R25401."
bound = false
+++

Part of: A reading keeps its unit and its bound until the program names one end.

Rules: 12.1; 10.1.

Red test: quartzite-mid::body::a_reading_in_millivolts_is_right_at_every_count.

Today only `if v.hi > x { .. }` and an argument of the same unit work, the rest is exit 3. A count maps to the unit by exact rationals (body/sense.rs `plan_reading`), one rounding, half a step joins the bound (N14-Q290).
