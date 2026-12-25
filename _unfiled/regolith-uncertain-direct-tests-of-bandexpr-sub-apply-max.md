+++
id = "01M9QQEM6PYVGKC18TMJND80H7"
title = "regolith-uncertain: direct tests of BandExpr::sub, apply, max, min (COV001)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-13T12:53:40Z"
updated = "2026-12-25T06:37:30Z"
labels = ["creates:crates/regolith/regolith-uncertain/tests/expr.rs"]
scope = ["changelog.d/**", "crates/regolith/regolith-uncertain/tests/expr.rs"]

[[acceptance]]
text = "Given BandExpr::sub, apply, max, min, when cargo test -p regolith-uncertain --test expr runs, then each form evaluates to its stated band"
bound = true
+++

COV001 on crates/regolith/regolith-uncertain/src/expr.rs blocks frob land of ~QYS8995: BandExpr.sub, apply, max, min reached by no test. Add real tests that build and evaluate each form.
