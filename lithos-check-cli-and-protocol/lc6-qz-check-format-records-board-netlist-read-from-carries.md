+++
id = "01MA67Q5Q92RHS1E76WKG40E01"
title = "LC6: qz check --format records; board_netlist read from --carries first"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:19Z"
updated = "2026-12-25T08:31:18Z"
idempotency_key = "plan-2026-12-19-LC6"
scope = ["crates/quartzite/qz/src/**", "crates/quartzite/qz/tests/**"]

[[links]]
kind = "blocked-by"
target = "01MA67PXW4Z2QHM5Z96MR0CZKD"

[[acceptance]]
text = "nextest qz::records_match_text passes on examples/blinky and examples/bldc_esc"
bound = false

[[acceptance]]
text = "missing board_netlist for a board-reading program is refused with a registered code"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3. Needs cargo: yes. Fail closed; every unrun check named; no invented codes (grep CODES.md first, STOP and report if absent). (LC6). Depends on: LC3 ~MR0CZKD (parallel with LC4). Not to run beside sim V3 work in crates/quartzite/qz/src (frob lease list). board_netlist is read from --carries first (L541); a missing netlist for a board-reading program is a coded refusal, never a fallback to a stale committed derived/ copy (plan R2: M00126 run_cache_absent_or_old).
