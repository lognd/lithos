+++
id = "01MA67PXW4Z2QHM5Z96MR0CZKD"
title = "LC3: lithos-protocol records types and fail-closed stream reader"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:11Z"
updated = "2026-12-25T08:31:17Z"
idempotency_key = "plan-2026-12-19-LC3"
scope = ["crates/lithos/lithos-protocol/src/**", "crates/lithos/lithos-protocol/tests/**", "crates/regolith/regolith-records/**"]

[[links]]
kind = "blocked-by"
target = "01MA5NRM0VBHKY49S4046WSTGJ"

[[acceptance]]
text = "nextest records_roundtrip passes"
bound = false

[[acceptance]]
text = "nextest records_malformed passes: unknown kind, v != 1, truncated stream, duplicate or missing summary are exit class 3"
bound = false

[[acceptance]]
text = "binary-float text such as 1e400, NaN, 0.1 is R00805 number_not_exact"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3 (LC3). Depends on: LC2 ~46WSTGJ. Needs cargo: yes. Types carry, request, claim_row, proof, diagnostic, summary; view, build_report, dependency_set are counted and ignored. No f32/f64 on any carry or bound path; one exact-number parser (regolith-num) at the records boundary.
