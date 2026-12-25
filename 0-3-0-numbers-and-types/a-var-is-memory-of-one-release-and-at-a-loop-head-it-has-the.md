+++
id = "01MAP51YWS3QSXX4KNR7PPXC30"
title = "A `var` is memory of one release, and at a loop head it has the range of its type"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:38Z"
updated = "2026-12-25T08:28:38Z"
idempotency_key = "plan-1-0-N-042"
aliases = ["plan N-042"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/refine.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/quartzite-front/src/typer/refine.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP51VXXH3VP5Y2HFBSDK56A"

[[acceptance]]
text = "`var s: u32 = 0; for x in a { s = (s + x).to(u32, .sat); }` builds and equals exact arithmetic, without the `.to` it is R25001; a `var` starts at its value in every release and takes no RAM when a register holds it."
bound = false
+++

Part of: What a test proves is used, and nothing more.

Rules: 10.2; 3.1.

Red test: quartzite-mid::body::a_var_starts_new_in_every_release.

Rulings: N-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`var` is exit 3 today, only a static is assigned. A `var` always has a start value, so there is no read before a write to check.
