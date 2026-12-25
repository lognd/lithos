+++
id = "01MAP55GTBDWYW2T33S88NBG0N"
title = "`cup export bom` writes a parts list that a shop can quote"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:34Z"
updated = "2026-12-25T08:30:34Z"
idempotency_key = "plan-1-0-U-154"
aliases = ["plan U-154"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/bom.rs", "creates:crates/cuprite/cup/src/export.rs"]
scope = ["crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-interchange/src/bom.rs", "crates/cuprite/cup/src/export.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP557Q2N21SC4H4S00JA1SW"

[[links]]
kind = "blocked-by"
target = "01MAP5580C5KGZSFQQERFYZ07A"

[[acceptance]]
text = "One CSV line for each different part: quantity, references in natural order (R2 before R10), maker, number, value, package; parts that are not fitted are left out and counted at the end of the run; quotes and commas in a field survive; a field that starts with `=`, `+`, `-` or `@` cannot run in a spreadsheet; two runs give the same bytes."
bound = false
+++

Part of: A board leaves cup as a netlist for KiCad and as a parts list for a shop.

Rules: 7.20a.

Red test: cup::cli::the_parts_list_of_esc_a_groups_equal_parts.

The text makes the parts list a view of a later version (lithos 10.1 line 719); 1.0/00_scope.md section 5 has it in 1.0. No prices, no stock, no supplier names.
