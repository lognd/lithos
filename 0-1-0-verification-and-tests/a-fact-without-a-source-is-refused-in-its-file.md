+++
id = "01MAP50AJGQZ30V9F9AW0H5S7V"
title = "A fact without a source is refused in its file"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:44Z"
updated = "2026-12-25T08:27:44Z"
idempotency_key = "plan-1-0-V-073"
aliases = ["plan V-073"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/facts/syntax.rs", "crates/cuprite/cuprite-front/src/facet.rs", "conformance/lithos/R25903_row_without_source/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "A register, limit, time or part row of a `.qzf`, `.qzp` or `.cupp` file that names no document and place is R25903 at that row. All fact files of the six M1 examples pass, each number with document, edition and section or table."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 16.1; lithos 4.9.

Red test: conformance/lithos/R25903_row_without_source.

Codes: R25903.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`verified` and `not verified` stand only in comments of the block files today, and a comment is no source. One `source` for a block of rows is enough when it names a table.
