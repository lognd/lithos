+++
id = "01MAP526EQ1C4XYWKPPJDK31V0"
title = "`f32` has a range and no infinity, and it is read wherever a number is read"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:45Z"
updated = "2026-12-25T08:28:45Z"
idempotency_key = "plan-1-0-N-055"
aliases = ["plan N-055"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/float.rs", "creates:crates/quartzite/quartzite-front/tests/float.rs"]
scope = ["crates/quartzite/quartzite-front/src/typer/float.rs", "crates/quartzite/quartzite-front/tests/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[acceptance]]
text = "`const k: f32 = 0.98;`, `static x: f32 = 0;`, `x * k + y`, comparisons and a function with `f32` parameters are typed with ranges that hold every value of a random run; on a part without a floating point unit the word `f32` is refused."
bound = false
+++

Part of: `f32` is a number like the others on a part with a floating point unit.

Rules: 9.1; 2.3.

Red test: quartzite-front::float::a_float_range_holds_every_value.

Rulings: N-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Ranges are rationals rounded outward after each operation. The record of the typed body has a step for exact numbers only: an `f32` has none.
