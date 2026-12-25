+++
id = "01M9ZVNF907X7QD9707JEW4SVE"
title = "quartzite: the raise to the ceiling for a lock body that a more urgent context can split (21.1, N14-L468)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T16:41:14Z"
updated = "2026-12-25T06:41:19Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "conformance/lithos/**", "changelog.d/**", "examples/**", "docs/spec/quartzite/**", "docs/spec/CODES.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "A lock body of several accesses that a more urgent context names is built with a masked region: mask_raise to the ceiling (BASEPRI on masking: threshold), mask_restore on exit; the other masking words stay refused by name"
bound = true

[[acceptance]]
text = "The budget d of the lock is compared with the estimate of the region; over it is Q64501 budget_estimate_exceeded; the report prints one line per masked lock region"
bound = true

[[acceptance]]
text = "Refuse and accept conformance cases, unit tests written red first, a DECISIONS row N14-L468, spec text, IC-QZ additive with the freeze test"
bound = true
+++
