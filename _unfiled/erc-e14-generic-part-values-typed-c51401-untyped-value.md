+++
id = "01MA436W4V3RC785X0J76F9RK6"
title = "ERC E14: generic part values typed (C51401 untyped_value)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-18T08:10:02Z"
updated = "2026-12-25T06:44:09Z"
scope = ["crates/cuprite/cuprite-board/src/untyped_value.rs", "crates/cuprite/cuprite-board/tests/untyped_value.rs", "conformance/cuprite/C51401*/**", "crates/cuprite/cuprite-board/src/lib.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/tests/chain.rs", "crates/cuprite/cuprite-board/tests/pull_path.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/cuprite/cup/tests/cli.rs", "conformance/cuprite/reports/sense_chain_inline_resistors/**", "changelog.d/01MA436W4V3RC785X0J76F9RK6.added.md"]

[[acceptance]]
text = "Given a generic part with a quoted string, an unknown size code, an enum outside its closed set or a value field with no tolerance, when cup check compiles it, then C51401 untyped_value refuses it once at the value; bounds, typed quantities, listed sizes and a source trailer are accepted"
bound = true
+++
