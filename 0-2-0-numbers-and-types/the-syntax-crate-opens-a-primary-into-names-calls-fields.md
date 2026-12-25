+++
id = "01MAP50J2D133QBR9GFGHS7J18"
title = "The syntax crate opens a primary into names, calls, fields, indexes and literals"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:52Z"
updated = "2026-12-25T08:27:52Z"
idempotency_key = "plan-1-0-N-011"
aliases = ["plan N-011"]
labels = ["1.0", "area-n"]
scope = ["crates/regolith/regolith-syntax/src/expr.rs", "crates/regolith/regolith-syntax/src/lib.rs", "crates/regolith/regolith-syntax/tests/expr.rs"]

[[acceptance]]
text = "For the 60 lines of the test every leaf of the tree is a name or a literal with its place: `f(x, k: 2).y`, `a[7:4]`, `[x, y]`, `if a { b } else { c }`, `5ms`, `0b1010_0001` and `x.to(u8, .sat)` each have their own node."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: lithos 3.3; 2.3.

Red test: regolith-syntax::expr::primaries_are_open.

`Expr::Atom(Span)` hides all of `f(x).y[i]`, so quartzite reads it again in tree.rs, fnbody.rs, constval.rs and rich.rs. Precedence and its refusals are done and stay.
