+++
id = "01MAKJB2F1MSEX75C9X5V3PVD6"
title = "Parser: state words _, same, cancelled in the state bracket (N14-M242)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-24T08:23:04Z"
updated = "2026-12-25T06:49:01Z"
scope = ["crates/regolith/regolith-syntax/src/states.rs", "crates/regolith/regolith-syntax/tests/expr.rs", "crates/regolith/regolith-syntax/tests/fmt_r2.rs"]

[[acceptance]]
text = "The state bracket parser accepts _ (alone, before an arrow, or after one), same (after an arrow, alone) and cancelled (as an outcome) and refuses the five M242 refusals with R10201 syntax_unexpected; the formatter round-trips them; tests pass."
bound = true
+++
