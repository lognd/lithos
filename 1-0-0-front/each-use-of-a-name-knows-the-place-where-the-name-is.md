+++
id = "01MAP5573VZMB63KHXPWCEC3M5"
title = "Each use of a name knows the place where the name is declared, for the editor and for messages"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5505M3YX66THCNHZ7VADQ"
reporter = "logandapp"
created = "2026-12-25T08:30:24Z"
updated = "2026-12-25T08:30:24Z"
idempotency_key = "plan-1-0-F-101"
aliases = ["plan F-101"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/check/mod.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP523NTS4GCTFDTQYSFQKK5"

[[links]]
kind = "blocked-by"
target = "01MAP5340HZ2RV3423RMYB6W6B"

[[acceptance]]
text = "For every name in the 13 programs the table gives file, line and column of its declaration, or the `use` line and the line of the package or board file that has it; the test prints the table for blinky and compares it."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 2.1; 1.0/00_scope.md 5 (editor server).

Red test: quartzite-front::items::every_name_of_blinky_knows_its_declaration.

The editor server of area D asks for it (go to definition, hover). The names of ~Y6F814T (F-092), ~VWH9X8C (F-094) and ~2ZWMHE7 (F-099) are in one table by then; add the place.
