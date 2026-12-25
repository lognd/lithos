+++
id = "01MAP52DR9FAF91TFJ4ZSQN0R9"
title = "An `f32` that could be infinite or not a number enters no place without a word"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:53Z"
updated = "2026-12-25T08:28:53Z"
idempotency_key = "plan-1-0-N-058"
aliases = ["plan N-058"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/float.rs", "creates:crates/quartzite/quartzite-front/tests/float.rs"]
scope = ["crates/quartzite/quartzite-front/src/typer/float.rs", "crates/quartzite/quartzite-front/tests/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP529V9F6CSD46XKWD2KWE7"

[[links]]
kind = "blocked-by"
target = "01MAP52A4Q99A08SCGNR9QTXJR"

[[acceptance]]
text = "`x / y` with `y` possibly 0 and `sqrt(x)` with `x` possibly negative are R25414, `x * y` of two unranged values is R25001 at its store and builds with `.sat`; with ranges of -4..=4 it builds bare."
bound = false
+++

Part of: `f32` is a number like the others on a part with a floating point unit.

Rules: 9.1; 3.1.

Red test: quartzite-front::float::no_value_leaves_the_finite_range.

Rulings: N-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

A filter that takes one NaN keeps it for ever (PX4 7902349f7 in 9.1): the check stands at the store, not at each use.
