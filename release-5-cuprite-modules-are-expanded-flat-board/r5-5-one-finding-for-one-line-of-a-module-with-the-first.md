+++
id = "01MANV4HPW0CNGEMWYZCWFX7QW"
title = "R5-5 one finding for one line of a module, with the first path and the number of the others"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:16Z"
updated = "2027-01-01T23:21:16Z"
idempotency_key = "designer-r5-5"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-board/**", "crates/cuprite/cup/**", "crates/regolith/regolith-diag/src/render.rs", "crates/regolith/regolith-diag/tests/render.rs", "examples/adc_batt/lithos.toml", "examples/blinky/lithos.toml", "examples/button/lithos.toml", "examples/fade/lithos.toml", "examples/hello/lithos.toml"]

[[links]]
kind = "blocked-by"
target = "01MANV4GJR8ZMT5SF3X5Z8FR21"

[[acceptance]]
text = "a pin left open in a module that a board places eight times prints one finding with the first path and the words and 7 more instances; --format json prints eight records"
bound = true

[[acceptance]]
text = "an assumed(..) in a module that a board places eight times counts as eight against [policy] waivers"
bound = true
+++

Rule: 7.3 The flat board, last sentences. Red tests: one_finding_for_eight_instances; a_waiver_counts_once_for_each_instance.

Standalone: Release 5 of the designer: cuprite modules are expanded
