+++
id = "01MA01Z3CB5B6JRZETSN0JP57D"
title = "cuprite: sense-chain map from inline resistor parts, and a note when the map is empty (R7)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-16T18:31:21Z"
updated = "2026-12-25T06:41:28Z"
labels = ["creates:conformance/cuprite/reports/**"]
scope = ["conformance/cuprite/reports/**", "docs/spec/cuprite/7_5_erc_obligations.md", "crates/cuprite/cuprite-board/src/transfer.rs", "crates/cuprite/cuprite-board/src/generic.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/src/chain.rs", "crates/cuprite/cuprite-board/tests/chain.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "A chain whose divider resistors are inline generic.resistor parts with r: and a tolerance gets a map from exact interval arithmetic"
bound = true

[[acceptance]]
text = "A chain left with no map is named with its cause by cup check"
bound = true
+++
