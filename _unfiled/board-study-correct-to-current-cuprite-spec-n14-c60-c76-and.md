+++
id = "01M9P8W95QPZ7GE002TZAPJJDT"
title = "board_study: correct to current cuprite spec (N14-C60..C76) and add fx_fpga fixture rows"
type = "task"
category = "in-progress"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-12T23:19:44Z"
updated = "2026-12-12T23:19:50Z"
labels = ["creates:changelog.d/**"]
scope = ["board_study/**", "conformance/cuprite/_fixtures/**", "changelog.d/**"]

[[acceptance]]
text = "conformance_lint passes on the worktree corpus"
bound = false

[[acceptance]]
text = "board_study cup files use only current-spec forms (no FET-pin rails without series path, no net_tie rails, closed dielectric enum, EIA or package sizes)"
bound = false
+++
