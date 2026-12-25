+++
id = "01MAP4ZDRT3NP6K7EHBC21BZGM"
title = "The longest time of a function is counted in its machine code"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:15Z"
updated = "2026-12-25T08:27:15Z"
idempotency_key = "plan-1-0-B-092"
aliases = ["plan B-092"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emit/src/longest.rs", "creates:crates/quartzite/quartzite-emit/tests/longest.rs"]
scope = ["crates/quartzite/quartzite-emit/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-mc/src/lib.rs", "crates/quartzite/quartzite-emit/src/longest.rs", "crates/quartzite/quartzite-emit/tests/longest.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "For each function of blinky the count gives the cycles from entry to return on the longest path, at the lower and at the upper end: classes of instructions, waits of the flash, loops times their bound, calls with what they call. A class without a row gives no number but its name."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 21.3; 29.5.4.

Red test: quartzite-emit::longest::the_count_equals_a_search_over_all_paths.

Rulings: B-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

C-081, C-085 and E-132 judge with it. stage9.rs has graph and loops already (`loops`, `graph_defects`); count an inner loop first. Test: 1,000 small random functions against a search over all paths, and later no run of the emulator is longer.
