+++
id = "01M9QGA5TF461CT9X7HMEQPQZ0"
title = "Slice 2 WP-D: g4 fact fixtures, sealed board carry, baseline and blinky from-source cases, refused-form files"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYANJG098B6KT9951KT5QJ"
reporter = "logandapp"
created = "2026-12-13T10:48:54Z"
updated = "2026-12-25T06:36:41Z"
scope = ["conformance/quartzite/_fixtures/**", "conformance/quartzite/_toolchain/src/**", "conformance/quartzite/_toolchain/e2e/blinky/**", "conformance/quartzite/_toolchain/e2e/baseline/**", "examples/blinky/**"]

[[acceptance]]
text = "Given quartzite 16.1b (N14-Q244 to N14-Q246), when conformance/quartzite/_fixtures/g4/ is read, then it holds the architecture, part and IP-block fact files of slice 2 plan 3.2 with a source line per value"
bound = true

[[acceptance]]
text = "Given cuprite 7.12 (N14-Q247), when conformance/quartzite/_fixtures/sensor_board_b/board_netlist.lart is parsed by regolith-carry, then it is accepted"
bound = true

[[acceptance]]
text = "Given 29.5.7, when e2e/blinky and e2e/baseline are read, then each holds source.toml and case.toml of the from-source form, without trace.txt"
bound = true
+++

WP-D of docs/notes/slice2_plan.md section 8. Inputs of rows 79 to 100.
