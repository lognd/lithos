+++
id = "01MAP546C2111Z7S32CSHWCJ7W"
title = "The wire guide moves one wire width for each turn and turns round at the edge of the spool"
type = "task"
category = "todo"
priority = "high"
points = 3
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:51Z"
updated = "2026-12-25T08:29:51Z"
idempotency_key = "plan-1-0-D-153"
aliases = ["plan D-153"]
labels = ["1.0", "area-d", "creates:examples/winder/**", "creates:crates/quartzite/qz/tests/three_programs.rs"]
scope = ["examples/winder/**", "crates/quartzite/qz/tests/three_programs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54394DPHZF7ZFBQ0YH1AW"

[[acceptance]]
text = "For three wire widths and two spool widths the guide lies within half a wire width of the computed place at each of 5000 turns; at the edge it turns round within one turn of the spindle. It starts from the switch at its left end."
bound = false
+++

Part of: Three new programs run on three other processors.

Rules: quartzite 8.1.

Red test: qz::three_programs::the_guide_follows_the_spindle.

Rulings: D-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

The ratio of steps is no whole number: carry the rest along in integers (as Bresenham did), or the guide runs away over 5000 turns.
