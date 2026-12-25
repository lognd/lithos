+++
id = "01MA4V62S2FA6GDPWQYDGM0HC2"
title = "parse paralleled-FET element lists in std.half_bridges (cuprite-front inst())"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 2
parent = "01MANYAHMFFE3AR3KWR2THXVCY"
reporter = "logandapp"
created = "2026-12-18T15:09:01Z"
updated = "2026-12-25T06:44:49Z"
labels = ["creates:crates/cuprite/cuprite-front/tests/inst_elements.rs"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/tests/inst_elements.rs", "crates/cuprite/cuprite-board/tests/netlist.rs"]

[[acceptance]]
text = "high: [[q[0], q[6]], q[2], q[4]] parses to three elements (two FETs, one, one); a bare element and a one-element list read identically; every malformed list shape is R10201 syntax_unexpected at the offending token; flat boards compile exactly as before"
bound = true
+++
