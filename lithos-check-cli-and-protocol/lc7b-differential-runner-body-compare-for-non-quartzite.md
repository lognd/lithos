+++
id = "01MA67Q6AV7P18SE9KYMVDQ7XM"
title = "LC7b: differential runner body compare for non-quartzite members, per-member [build], edits c and e"
type = "task"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:20Z"
updated = "2026-12-25T08:31:20Z"
idempotency_key = "plan-2026-12-19-LC7b"
scope = ["crates/lithos/lithos-conformance/src/**", "crates/lithos/lithos-conformance/tests/**"]

[[acceptance]]
text = "nextest differential_* with a fake Invoker pass: mask-only difference passes"
bound = false

[[acceptance]]
text = "any other body difference prints R26345 erasure_violated"
bound = false

[[acceptance]]
text = "not_run never counts as a pass"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3. Needs cargo: yes. Fail closed; every unrun check named; no invented codes (grep CODES.md first, STOP and report if absent). (LC7b). Depends on: none (parallel). Under edit b and a_aliases compare non-quartzite member bodies masking exactly request_hash, hash, self_hash, source (plan R10); per-member [build] table; edit c and e (flags) support; stays fail closed, not_run is never a pass.
