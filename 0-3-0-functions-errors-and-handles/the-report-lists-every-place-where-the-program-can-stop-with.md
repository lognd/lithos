+++
id = "01MAP53BEK6V6Y1WPN0V57DJYC"
title = "The report lists every place where the program can stop, with file, line and number"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:23Z"
updated = "2026-12-25T08:29:23Z"
idempotency_key = "plan-1-0-E-120"
aliases = ["plan E-120"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-mid/src/lower.rs", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[acceptance]]
text = "For a program with `.to(u8, .trap)`, a fault by name, a deadline and a stack guard the report has one line for each, the first two as sites of the program, the others as broken premises; the number in the black box leads to its line."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.2; 39.2.

Red test: qz::report::every_panic_site_is_listed_with_its_line.

G1: what the types do not exclude is an outcome or stands on this list. The number is that of Trap(site) in the low-level form; two builds give the same numbers.
