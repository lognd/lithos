+++
id = "01M9ZZ25ESPNWV4WK920VXYQ2A"
title = "examples/quad_fc: quadcopter flight controller stress example"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAJPX3G5WXMRBR9MM5Y2R"
reporter = "logandapp"
created = "2026-12-16T17:40:35Z"
updated = "2026-12-25T06:41:24Z"
labels = ["creates:examples/quad_fc/**"]
scope = ["examples/quad_fc/**", "changelog.d/*"]

[[acceptance]]
text = "examples/quad_fc passes cup check in a temp copy (exit 0 stated honestly)"
bound = true

[[acceptance]]
text = "qz check and qz build outputs recorded in README, with every unsupported feature listed as not checked or not lowered"
bound = true

[[acceptance]]
text = "README states only what was run; chip data labelled not verified against the datasheet text"
bound = true
+++
