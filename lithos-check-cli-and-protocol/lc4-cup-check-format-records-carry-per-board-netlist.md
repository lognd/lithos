+++
id = "01MA67Q5DAWHAD5Q4MKRM2KXY7"
title = "LC4: cup check --format records (carry per board netlist)"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:19Z"
updated = "2026-12-25T08:31:18Z"
idempotency_key = "plan-2026-12-19-LC4"
scope = ["crates/cuprite/cup/src/**", "crates/cuprite/cup/tests/**"]

[[links]]
kind = "blocked-by"
target = "01MA67PXW4Z2QHM5Z96MR0CZKD"

[[acceptance]]
text = "nextest cup::records_stream_equals_plain_carries passes"
bound = false

[[acceptance]]
text = "work tree unchanged after a records run"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3. Needs cargo: yes. Fail closed; every unrun check named; no invented codes (grep CODES.md first, STOP and report if absent). (LC4). Depends on: LC3 ~MR0CZKD; ERC tickets holding crates/cuprite/cup/src/check.rs must have landed (run frob lease list before dispatch). One carry per board netlist, one diagnostic per not-checked entry, one summary; byte-equal to plain-mode carries; writes no file; flags --workspace --member --carries.
