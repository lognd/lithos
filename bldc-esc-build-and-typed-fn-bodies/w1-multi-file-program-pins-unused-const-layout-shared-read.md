+++
id = "01M9VRS9TAQRVTE0VZ5816M1P3"
title = "W1: multi-file program, pins.unused, const/layout/shared read, value syntax"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01M9VS89NNTMV1SQWRPCZ5VG5N"
reporter = "logandapp"
created = "2026-12-15T02:33:56Z"
updated = "2026-12-15T02:53:54Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/DECISIONS.md", "examples/bldc_esc/**"]

[[acceptance]]
text = "a Blinky split into two files builds the same image as the one-file source"
bound = true

[[acceptance]]
text = "policy pins.unused is read; MCU pins listed nc with no policy is Q07104"
bound = true

[[acceptance]]
text = "const, layout, shared and plant are read and refused as not built only after every other finding"
bound = true

[[acceptance]]
text = "operators, ranges, +/-, method chains and units V, A, dB parse"
bound = true

[[acceptance]]
text = "qz check of the shipped two-file bldc_esc stops at board.tim1.take"
bound = true
+++
