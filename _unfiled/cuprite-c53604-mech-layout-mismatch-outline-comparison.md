+++
id = "01M9YCEPZ24ZNY824HA387B6Y0"
title = "cuprite: C53604 mech_layout_mismatch outline comparison"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-16T02:56:09Z"
updated = "2026-12-25T06:40:53Z"
scope = ["crates/cuprite/cuprite-interchange/**", "crates/cuprite/cuprite-board/src/layout.rs", "crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "conformance/cuprite/C53604_mech_layout_mismatch/**", "docs/notes/CUPRITE_AGENT_NOTES_2026-12-15.md", "docs/notes/DECISION_ROWS_cuprite_round6.md", "changelog.d/**", "crates/cuprite/cuprite-board/src/lib.rs"]

[[acceptance]]
text = "C53604 refuses a rect outline whose extents differ from the Edge.Cuts bounding box by more than 0.05 mm, at src/board.cup:1:1, and accepts the clean layout (corpus case, both sides)"
bound = true

[[acceptance]]
text = "Tests: tolerance edge (0.04 passes, 0.06 refuses), arcs and unreadable outlines are named not guessed, a wrong expectation fails the corpus check"
bound = true

[[acceptance]]
text = "Positions of mounting holes, thermal pads, connectors and mount_face stay uncompared and are printed by cup check"
bound = true
+++
