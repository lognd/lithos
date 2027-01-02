+++
id = "01MANV4NG80BBFDTTADMTR6Z0T"
title = "R5-8 KiCad export and layout comparison of a board with modules"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4BZK9Y7S6M0WSPF29VTS"
reporter = "logandapp"
created = "2026-12-25T05:35:20Z"
updated = "2027-01-02T10:33:25Z"
idempotency_key = "designer-r5-8"
labels = ["designer-r5", "standalone"]
scope = ["crates/cuprite/cuprite-board/**", "crates/cuprite/cuprite-interchange/**", "crates/cuprite/cup/**"]

[[links]]
kind = "blocked-by"
target = "01MANV4GJR8ZMT5SF3X5Z8FR21"

[[acceptance]]
text = "cup export kicad of each twin writes the same netlist for modular.cup and flat.cup when __ is read as ., with the instance path in lithos.path"
bound = false
+++

Rule: 7.3 The flat board; 7.20 R1 to R10 already speak of instance paths. layout.rs refuses a board with instances today. Red test: kicad_export_of_a_twin_is_the_flat_export.

Standalone: Release 5 of the designer: cuprite modules are expanded
