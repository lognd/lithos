+++
id = "01MAP501J7SV8X2B80DQ8BQRPQ"
title = "A run line without a budget and a run line with a number as priority are refused by their codes"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:35Z"
updated = "2026-12-25T08:27:35Z"
idempotency_key = "plan-1-0-C-012"
aliases = ["plan C-012"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "conformance/quartzite/Q10350_*/**", "conformance/quartzite/Q37201_*/**", "crates/quartzite/qz/tests/decisions.rs"]

[[acceptance]]
text = "`run monitor() every 1s deadline 1s;` is Q37201 at the run line with the words to write; `run ctl() every 10ms budget 5us priority: 3;` is Q10350. Both full cases run in CI, refuse and accept."
bound = false
+++

Part of: Run lines are read in full and each context has one record.

Rules: 20.1; 27.5.

Red test: conformance/quartzite/Q37201_decision_task_budget_missing.

Codes: Q10350 Q37201.

Today both lines end as `not built`, exit 3 (items/task.rs). Q37201 is an open decision like Q37209: keep the budget optional in the front and raise the code in `decisions` of graph/mod.rs.
