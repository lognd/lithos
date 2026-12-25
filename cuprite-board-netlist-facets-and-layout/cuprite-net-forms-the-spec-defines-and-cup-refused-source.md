+++
id = "01MA07W3K8FG8M9EXCYDA5XS33"
title = "cuprite: net forms the spec defines and cup refused: source trailer, arbitrated_by, edge, gpio.in_pu/in_pd/any (R10b)"
type = "bug"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-16T20:14:34Z"
updated = "2026-12-25T06:41:37Z"
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/cuprite/cuprite-board/tests/data/**", "conformance/cuprite/C52201_af_illegal*/**", "docs/spec/cuprite/7_3_board_model.md", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "A net or rail with an edge clause, an arbitrated_by clause or a source trailer, and a port with a source trailer, compiles; each is named in the not-checked line, never dropped"
bound = true

[[acceptance]]
text = "gpio.in_pu, gpio.in_pd and gpio.any are accepted on any signal pin; a pull on gpio.out, gpio.od or analog stays C52201 af_illegal"
bound = true

[[acceptance]]
text = "decision row and spec text state the three forms"
bound = true
+++
