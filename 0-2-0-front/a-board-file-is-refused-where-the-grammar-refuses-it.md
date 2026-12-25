+++
id = "01MAP50ZQT0NTJAQMN10SJSTFF"
title = "A board file is refused where the grammar refuses it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:06Z"
updated = "2026-12-25T08:28:06Z"
idempotency_key = "plan-1-0-F-032"
aliases = ["plan F-032"]
labels = ["1.0", "area-f"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cuprite-front/src/cursor.rs", "crates/cuprite/cuprite-front/tests/board_rows.rs", "crates/regolith/regolith-syntax/src/parser.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[links]]
kind = "blocked-by"
target = "01MAP50WGXQEC6S4MY1XBCFZQD"

[[acceptance]]
text = "With a comma deleted (`~ norm(3sigma) size: 0402`, accepted today), a `part` line without `;`, `net led: pushpull { .. }` and `/* */`, `cup check` gives one code at the place (three of the four end as `not built` today); the ten boards still pass."
bound = false
+++

Part of: Every other file of a workspace is read by the same parser.

Rules: cuprite 7.3; lithos 3.3.

Red test: cuprite-front::board_rows::a_missing_comma_in_a_part_record_is_refused.

cuprite-front reads tokens through its own cursor. First step: run the parser for `.cup` before the reader; then let the reader take records from the tree. Facet files (`.cupp`) go the same way.
