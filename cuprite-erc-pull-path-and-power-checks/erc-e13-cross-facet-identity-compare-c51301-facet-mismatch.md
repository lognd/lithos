+++
id = "01MA436VPX432BA82B9MAVPCNA"
title = "ERC E13: cross-facet identity compare (C51301 facet_mismatch)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T08:10:01Z"
updated = "2026-12-25T06:44:07Z"
scope = ["crates/cuprite/cuprite-board/src/facet_consistency.rs", "crates/cuprite/cuprite-board/tests/facet_consistency.rs", "conformance/cuprite/C51301*/**", "conformance/cuprite/_fixtures/pkgs/lib.fx/**", "docs/notes/ERC_E13_E14_GAPS.md", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs"]

[[acceptance]]
text = "Given a board that uses one identity loaded with two facets that differ in package or pin set, when cup check compiles it, then C51301 facet_mismatch refuses it once at the part; identical duplicates and agreeing any_of alternates are accepted"
bound = true
+++
