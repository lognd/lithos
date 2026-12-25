+++
id = "01MAP53RK4ZPCVBTPCHJQZ83GA"
title = "`==` between `f32` values is refused with a range test as the fix"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:37Z"
updated = "2026-12-25T08:29:37Z"
idempotency_key = "plan-1-0-N-059"
aliases = ["plan N-059"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/float.rs"]
scope = ["conformance/lithos/R25506_float_equality*/**", "crates/quartzite/quartzite-front/src/typer/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP526EQ1C4XYWKPPJDK31V0"

[[acceptance]]
text = "`x == 0.1` and `x != y` are R25506 and offer `x in a..=b`; both cases run on both sides."
bound = false
+++

Part of: `f32` is a number like the others on a part with a floating point unit.

Rules: 9.1; 10.1.

Red test: conformance/lithos/R25506_float_equality.

Codes: R25506.

Rulings: N-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

`in a..=b` has to be built for this: it is two comparisons and an `and`.
