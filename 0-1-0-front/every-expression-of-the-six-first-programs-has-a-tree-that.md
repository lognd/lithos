+++
id = "01MAP4YT4RMJ54V0M7Y3DVP0ZA"
title = "Every expression of the six first programs has a tree that shows its operator order"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:54Z"
updated = "2026-12-25T08:26:54Z"
idempotency_key = "plan-1-0-F-013"
aliases = ["plan F-013"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs"]
scope = ["crates/regolith/regolith-syntax/src/expr.rs", "crates/regolith/regolith-syntax/src/semantic.rs", "crates/regolith/regolith-syntax/tests/expr.rs", "crates/regolith/regolith-syntax/src/tree.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YSW8F8FQK3V2GWPGS3X6"

[[acceptance]]
text = "Each expression of the six programs and each row of rule X7, printed with all parentheses, parses back to the same tree; `a and b or c`, `a < b < c` and `a | b & c` keep their codes at the second operator; 300 nested parentheses give a code, not a crash."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: quartzite 2.0; lithos 3.3; grammar X3 X4 X7 X8.

Red test: regolith-syntax::tree::printed_with_all_parentheses_an_expression_has_the_same_tree.

expr.rs yields spans only; quartzite-front has four more expression readers (tree.rs, fnbody.rs, outcome/arms.rs, pct.rs), each with its own operator order. semantic.rs (K7 hash) must give the same hash before and after.
