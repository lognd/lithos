+++
id = "01MA67QCAM5MBXGQVH23YVS9KA"
title = "LC5b: lithos init minimal (writes [packages] lines) for prep = init"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:26Z"
updated = "2026-12-25T08:31:19Z"
idempotency_key = "plan-2026-12-19-LC5b"
scope = ["crates/lithos/lithos-cli/src/init.rs", "crates/lithos/magnetite/**"]

[[links]]
kind = "blocked-by"
target = "01MA67QC1QHGB830YQZAWR9SVE"

[[acceptance]]
text = "nextest lithos-cli::init_writes_packages passes"
bound = false

[[acceptance]]
text = "case M00121_not_a_clone runs"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3. Needs cargo: yes. Fail closed; every unrun check named; no invented codes (grep CODES.md first, STOP and report if absent). (LC5b). Depends on: LC5 (id printed below once filed). N14-L338: lithos init writes [packages] hashes; needs a git clone, the runner commits the scratch copy first (11.11).
