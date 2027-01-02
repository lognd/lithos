+++
id = "01MANV4JQX82F1A6B7DEQHC1CV"
title = "R5-6 what a module says and v0 does not check: port_bands:<module>, proves:<module>, placed by no board"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:17Z"
updated = "2027-01-01T23:56:28Z"
idempotency_key = "designer-r5-6"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-front/**", "crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**"]

[[links]]
kind = "blocked-by"
target = "01MANV4GJR8ZMT5SF3X5Z8FR21"

[[acceptance]]
text = "a module with bands on a port adds port_bands:<module> once however often it is placed; a module with a proves clause is read and adds proves:<module>"
bound = true

[[acceptance]]
text = "a module that no board of its file places prints one line and changes no exit code"
bound = true
+++

Rule: 7.3 What a module says and v0 does not check. Today a proves clause stops the run as not built. Red tests: port_bands_named_once_per_module; proves_is_read; module_placed_by_no_board_is_said.

Standalone: Release 5 of the designer: cuprite modules are expanded
