+++
id = "01MA67Q60E1F15E3JCAH17WTSR"
title = "LC7a: qz front builds unit alias items; qz_g1_rename a/ b/ made non-vacuous, golden retaken"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MANYAH96HRXNARYH62JDK7NA"
reporter = "logandapp"
created = "2026-12-19T04:07:19Z"
updated = "2026-12-25T06:46:58Z"
idempotency_key = "plan-2026-12-19-LC7a"
scope = ["crates/quartzite/quartzite-front/**", "conformance/lithos/differential/qz_g1_rename/**", "conformance/quartzite/**"]

[[acceptance]]
text = "nextest quartzite-front unit tests for unit alias items pass"
bound = false

[[acceptance]]
text = "image of a/ unchanged by aliasing alone"
bound = false

[[acceptance]]
text = "golden.txt retaken from the real build; card states how"
bound = false
+++

Plan: docs/notes/LITHOS_CHECK_PLAN_2026-12-19.md section 3. Needs cargo: yes. Fail closed; every unrun check named; no invented codes (grep CODES.md first, STOP and report if absent). (LC7a). Depends on: none (parallel with LC2..LC6). Today qz_g1_rename is VACUOUS: aliases sit in firmware/tests/current_step.qz, which qz build does not read. Move amp and volt into firmware/prelude.qz or esc.qz in both a/ and b/; retake golden.txt from the real build and record how; golden hash is a tripwire (8a26 -> 9844 drift risk). Plan R5: rename only aliases the workspace declares. Image identity = PT_LOAD bytes sha256 (plan R7).
