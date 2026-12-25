+++
id = "01MAM7BNM6092NEV3SCFACRDTX"
title = "quartzite-front: outcome match/error-expr reader; Q25812 Q25813 Q25814 checks"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAMPW4SYD74S6S9W6DPSZ"
reporter = "logandapp"
created = "2026-12-24T14:30:24Z"
updated = "2026-12-25T06:49:17Z"
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/src/outcome/arms.rs", "crates/quartzite/quartzite-front/src/outcome/sets.rs", "crates/quartzite/quartzite-front/tests/diag.rs", "crates/quartzite/quartzite-front/tests/error_sets.rs", "crates/quartzite/quartzite-front/tests/items.rs", "crates/quartzite/quartzite-front/tests/outcome_arms.rs"]

[[acceptance]]
text = "A span-carrying reader reads match arms (ok(v), ok, none, error(e), error.Name, error.Name(x), _) and error.Name / error.Name(x) expressions; the error item checks emit Q25812 (repeated set name), Q25813 (undeclared bare set in a signature), Q25814 (differing payload restatement) at the case positions under qz check; Q25817 stays blocked."
bound = true
+++
