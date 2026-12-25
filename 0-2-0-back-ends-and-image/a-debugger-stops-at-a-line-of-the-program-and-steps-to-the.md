+++
id = "01MAP519QXEB55ZV31NXT654VB"
title = "A debugger stops at a line of the program and steps to the next one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:16Z"
updated = "2026-12-25T08:28:16Z"
idempotency_key = "plan-1-0-B-102"
aliases = ["plan B-102"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/dwarf.rs", "creates:crates/quartzite/quartzite-link/tests/dwarf.rs"]
scope = ["crates/quartzite/quartzite-link/src/elf.rs", "crates/quartzite/quartzite-link/src/lib.rs", ".github/workflows/ci.yml", "crates/quartzite/quartzite-link/src/dwarf.rs", "crates/quartzite/quartzite-link/tests/dwarf.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[acceptance]]
text = "`gdb -batch` on the image of bldc_esc answers `info line` for 50 addresses with esc.qz and the line of the record, and finds the address of `break esc.qz:31`. The file has sections, symbols and a table of lines with paths from the root of the workspace; the bytes in flash are those of before."
bound = false
+++

Part of: The files of a build serve programmers, debuggers and people.

Rules: 29.1; 29.5.5.

Red test: quartzite-link::dwarf::every_line_of_the_record_is_found_by_gdb.

gdb reads nothing from our file today: it has no section headers (tried; llvm-objdump reads it). Write DWARF 5: line table, one unit for each source file, abbreviations. `lines[]` of the record has the spans. Generated code has no line.
