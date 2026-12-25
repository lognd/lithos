+++
id = "01MAP54R42PZGQRJDAAFM4H3RR"
title = "Each symbol of a KiCad schematic finds its part file, and each without one is named"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:09Z"
updated = "2026-12-25T08:30:09Z"
idempotency_key = "plan-1-0-U-172"
aliases = ["plan U-172"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/match_parts.rs", "creates:crates/cuprite/cuprite-interchange/tests/match_parts.rs"]
scope = ["crates/cuprite/cuprite-interchange/src/match_parts.rs", "crates/cuprite/cuprite-interchange/tests/match_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54PC3VFZ8713W99YVS6DC"

[[acceptance]]
text = "The field `lithos.facet`, else `MPN`, else a value equal to an `mpn` picks the part file; pads that differ between symbol and file are refused with both lists; a symbol without a file is known by its pin types only and gives one open row; the run prints how many parts were found by which of the three."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.12; 7.20.

Red test: cuprite-interchange::match_parts::every_symbol_finds_its_file_or_is_named.

Rulings: U-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

A wrong match is worse than none: two files with one `mpn` are refused, and a value is compared as a whole, never as a prefix. Pads are compared by number, never by name.
