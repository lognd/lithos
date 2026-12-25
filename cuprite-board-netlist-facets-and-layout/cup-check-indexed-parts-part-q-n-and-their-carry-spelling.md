+++
id = "01M9VF0YGS9BA1Q3K7V00VAN6Q"
title = "cup check: indexed parts (part q[n]) and their carry spelling"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-14T23:43:21Z"
updated = "2026-12-25T06:39:10Z"
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/cuprite/cuprite-front/src/board.rs", "crates/regolith/regolith-carry/src/value.rs", "crates/regolith/regolith-carry/tests/api.rs", "docs/spec/DECISIONS.md", "docs/spec/lithos/registry/CANON.md"]

[[acceptance]]
text = "given a board with an indexed part, when cup check runs, then each element is a part of the netlist named by its instance path, and an index naming no element is R20201"
bound = true
+++
