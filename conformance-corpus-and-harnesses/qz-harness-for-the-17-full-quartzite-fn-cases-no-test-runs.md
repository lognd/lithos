+++
id = "01MA53NE3P2NKQ4WSF64C74Z08"
title = "qz harness for the 17 full quartzite fn cases no test runs"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-18T17:37:13Z"
updated = "2026-12-25T06:45:02Z"
labels = ["creates:crates/quartzite/qz/tests/fn_cases_full.rs"]
scope = ["crates/quartzite/qz/tests/fn_cases_full.rs"]

[[acceptance]]
text = "each listed full case runs through qz check on both sides in a new test; those that pass are asserted, those whose emitter is not built are in an ignored red-until list with the code named; no conformance dir is edited."
bound = true
+++
