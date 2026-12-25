+++
id = "01M9QCPVRT1GBAXK487W8M4QBE"
title = "Slice 2 plan: Blinky from .qz source through the slice-1 back end (plan, spec rows, models)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T09:45:55Z"
updated = "2026-12-25T06:36:37Z"
scope = ["docs/notes/**", "design/**", "docs/spec/**"]

[[acceptance]]
text = "Given slice 2, when docs/notes/slice2_plan.md is read, then it names the front-end subset, the board and facet inputs, the stages and crates, the signatures between them, the red/green test rows and disjoint work packages"
bound = true

[[acceptance]]
text = "Given the spec holes the plan found in the toolchain contracts, when docs/spec is read, then each fixed hole is a numbered decision row applied in its section and each open one is listed with its owner package"
bound = true

[[acceptance]]
text = "Given the plan, when grimble check runs, then the models hold the slice 2 nodes, flows and vmodel rows and the gate exits 0"
bound = true
+++

Plan only, no code. Slice 2 of docs/notes/test_plan_v0.md: e2e/blinky compiled from .qz source for the STM32G4 board through the slice-1 back end.
