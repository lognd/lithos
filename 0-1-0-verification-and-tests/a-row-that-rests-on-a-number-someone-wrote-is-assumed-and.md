+++
id = "01MAP4ZY752FPP575GXDZV0075"
title = "A row that rests on a number someone wrote is assumed, and the number is listed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:31Z"
updated = "2026-12-25T08:27:31Z"
idempotency_key = "plan-1-0-V-072"
aliases = ["plan V-072"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/rows.rs"]
scope = ["crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/tests/rows.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4ZNC9QP865W9FBA735JFN"

[[links]]
kind = "blocked-by"
target = "01MAP4ZNN2TS0CWFTS2B5K7YFF"

[[acceptance]]
text = "In adc_batt the parasitic band, the LED voltage and each other hand-written number stand under ASSUMED with file, line and the rows that read them. When one fact changes from `typical` to a limit of the data sheet, exactly those rows move to PROVED."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.4; lithos 4.6.

Red test: qz::rows::a_row_that_reads_a_written_number_is_assumed.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The kind travels with the number: a derived value takes the weakest kind that went into it, a margin factor in the source included (defects 142 and 143). A missing kind counts as written.
