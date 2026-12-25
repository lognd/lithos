+++
id = "01MA67QTPYS0ZY6GDR0Y7XDEX8"
title = "LC7: flip qz_g1_rename and qz_g1_noclaims to status full (lint 7 -> 5)"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 2
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-19T04:07:40Z"
updated = "2026-12-25T08:31:21Z"
idempotency_key = "plan-2026-12-19-LC7"
scope = ["conformance/lithos/differential/qz_g1_rename/**", "conformance/lithos/differential/qz_g1_noclaims/**"]

[[links]]
kind = "blocked-by"
target = "01MA67Q5Q92RHS1E76WKG40E01"

[[links]]
kind = "blocked-by"
target = "01MA67Q60E1F15E3JCAH17WTSR"

[[links]]
kind = "blocked-by"
target = "01MA67Q6AV7P18SE9KYMVDQ7XM"

[[links]]
kind = "blocked-by"
target = "01MA67QC1QHGB830YQZAWR9SVE"

[[links]]
kind = "blocked-by"
target = "01MA67QCAM5MBXGQVH23YVS9KA"

[[acceptance]]
text = "nextest lithos-conformance::differential_qz_g1_rename and differential_qz_g1_noclaims pass with real lithos, qz, cup"
bound = false

[[acceptance]]
text = "conformance_lint differential_required_missing = 5"
bound = false

[[acceptance]]
text = "cards state join: not run"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3 (LC7). Depends on: LC5 ~AWR9SVE, LC5b ~3YVS9KA, LC6 ~KG40E01, LC7a ~H17WTSR, LC7b ~MVDQ7XM. Needs cargo: yes. Cards must say 'join: not run' (green proves only image independence; never claim the join passed). Never weaken REQUIRED_DIFF in tools/conformance_lint.py.
