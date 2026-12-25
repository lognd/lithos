+++
id = "01MAP55W0BT0VWFB9AJW98849N"
title = "The mark of a step says exactly whether the step can fail"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54RZ8JEKNWFW2RW25X543"
reporter = "logandapp"
created = "2026-12-25T08:30:46Z"
updated = "2026-12-25T08:30:46Z"
idempotency_key = "plan-1-0-E-303"
aliases = ["plan E-303"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "conformance/quartzite/Q25803*/**", "conformance/quartzite/Q25804*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP55CG98SQF2RATT9BK39W4"

[[acceptance]]
text = "A step that adds `none` or an error behind `|>` is Q25803, one that adds nothing behind `!>` is Q25804, each at the mark with the other mark as an edit; both full cases run on both sides."
bound = false
+++

Part of: A chain is read from left to right and hides no error.

Rules: 15.3.

Red test: conformance/quartzite/Q25803_chain_plain_mark_adds_member.

Codes: Q25803 Q25804.

A step adds what its result has and its input has not; what the input carries is not added again. Q25809 and Q34017 are retired: types are flat, and the order of effects is fixed.
