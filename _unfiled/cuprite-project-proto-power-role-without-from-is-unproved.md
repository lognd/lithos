+++
id = "01MAHV92T9HJ2CY6E1DDC2EBKT"
title = "cuprite: project proto power role without from is unproved, from any is a source (N14-L907)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-23T16:20:48Z"
updated = "2026-12-25T06:48:24Z"
scope = ["conformance/cuprite/C50401_rail_source__proto_power_from_any/card.md", "conformance/cuprite/C50401_rail_source__proto_power_from_any/expect.toml", "conformance/cuprite/C50401_rail_source__proto_power_load/card.md", "conformance/cuprite/C50401_rail_source__proto_power_load/expect.toml", "conformance/cuprite/C50401_rail_source__proto_power_no_from_unproved/card.md", "conformance/cuprite/C50401_rail_source__proto_power_no_from_unproved/expect.toml", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/rail_source.rs", "crates/cuprite/cuprite-board/tests/proto_power.rs", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/src/lib.rs", "docs/spec/DECISIONS.md", "docs/spec/cuprite/7_11_power_budget_by_mode.md", "docs/spec/cuprite/7_22_decision_index.md", "docs/spec/cuprite/7_5_erc_obligations.md", "docs/spec/cuprite/7_6_interface_protos.md"]

[[acceptance]]
text = "A project proto power role with no from on a rail is unproved missing_fact <port>.<role>.from in E4; from: any counts as an E4 source where the rail's from list does not name it; decision row N14-L907 and 7.6 text landed."
bound = true
+++
