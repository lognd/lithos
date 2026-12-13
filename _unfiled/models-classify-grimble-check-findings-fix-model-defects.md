+++
id = "01M9PKQ4780SAJ714T5QG50J2N"
title = "Models: classify grimble check findings, fix model defects, planned markers, ch14 layers"
type = "task"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-13T02:29:09Z"
updated = "2026-12-13T02:39:39Z"

[[acceptance]]
text = "arch_to_grmb is a bootstrap that refuses to overwrite the authored model (N14-L311); its tests pass"
bound = false

[[acceptance]]
text = "the code model passes layer_lint --model against the 14.2.2 fence"
bound = false

[[acceptance]]
text = "every design/*.grmb file is in grimble fmt normal form"
bound = false
+++
