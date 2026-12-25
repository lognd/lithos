+++
id = "01MAP50F016XCQBE2EFW4KTJK9"
title = "The two files of one processor name the same pins and functions"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:49Z"
updated = "2026-12-25T08:27:49Z"
idempotency_key = "plan-1-0-U-193"
aliases = ["plan U-193"]
labels = ["1.0", "area-u", "creates:crates/quartzite/qz/tests/part_files_agree.rs"]
scope = ["crates/quartzite/qz/tests/part_files_agree.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z3QGNWN3597CJ7FNTQG9"

[[acceptance]]
text = "A test reads facets.cupp and the .qzf file of each processor in the examples and lists every pin and every alternate function that stands in only one of them; the list is empty for the G474; a function misspelt in one file fails the test."
bound = false
+++

Part of: The processors and small parts of the reference boards have the facts of their data sheets.

Rules: 7.5 E13; quartzite 16.

Red test: qz::part_files_agree::the_g474_files_name_the_same_pins.

This is the firmware half of E13 (`join:E13_firmware_pin_set`), done once for each part instead of in each build.
