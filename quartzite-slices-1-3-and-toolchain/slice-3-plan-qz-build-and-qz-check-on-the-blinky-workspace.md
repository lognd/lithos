+++
id = "01M9QY442YREPNBZZWMJ57QARQ"
title = "Slice 3 plan: qz build and qz check on the Blinky workspace, with diagnostics a new user can follow (plan, models)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T14:50:15Z"
updated = "2026-12-25T06:37:51Z"
scope = ["docs/notes/**", "design/**"]

[[acceptance]]
text = "Given slice 3, when docs/notes/slice3_plan.md is read, then it names the subset, the stages and crates, the interfaces, the spec holes with their owner package, the red/green test rows and disjoint work packages in waves"
bound = true

[[acceptance]]
text = "Given the plan, when grimble check runs, then the models hold the slice 3 nodes, flows, steps and vmodel rows and the gate exits 0"
bound = true
+++

Plan only, no code, no spec edit, no conformance file. Slice 3 toward quartzite + cuprite 0.1: the qz binary (check, build) over the example Blinky workspace.
