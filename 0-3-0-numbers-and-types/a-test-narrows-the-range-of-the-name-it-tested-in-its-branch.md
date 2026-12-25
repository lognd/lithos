+++
id = "01MAP529V9F6CSD46XKWD2KWE7"
title = "A test narrows the range of the name it tested, in its branch and after an early exit"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:49Z"
updated = "2026-12-25T08:28:49Z"
idempotency_key = "plan-1-0-N-040"
aliases = ["plan N-040"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/refine.rs", "creates:crates/quartzite/quartzite-front/tests/refine.rs"]
scope = ["crates/quartzite/quartzite-front/src/typer/refine.rs", "crates/quartzite/quartzite-front/tests/refine.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50H3SQBRJJ06D6X7EW79C"

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[acceptance]]
text = "`if b > 0 { q = a /_ b; }`, `if b == 0 { return; } q = a /_ b;` and `if x <= 100 and b != 0 { .. }` build, and after an assignment to `b` the line is Q45301 again; for all programs of three statements over 3-bit numbers the range holds every value reached."
bound = false
+++

Part of: What a test proves is used, and nothing more.

Rules: 3.1.

Red test: quartzite-front::refine::a_range_holds_every_value_reached.

Rulings: N-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Nothing is narrowed today: the guarded division is still Q45301. A shared object is never narrowed, only its copy in a `let`.
