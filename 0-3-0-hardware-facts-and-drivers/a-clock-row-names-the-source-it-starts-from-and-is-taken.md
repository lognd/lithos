+++
id = "01MAP5WYV8PZV7SQWW1K7PM7GZ"
title = "A clock row names the source it starts from and is taken only on a board that has that source"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:22Z"
updated = "2026-12-25T08:43:22Z"
idempotency_key = "plan-1-0-H-052"
aliases = ["plan H-052"]
labels = ["1.0", "area-h", "creates:packages/lib.st/**"]
scope = ["crates/quartzite/quartzite-front/src/facts/mod.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/tests/facts.rs", "packages/lib.st/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WG9NFPGND2G2XJGP4JN2"

[[acceptance]]
text = "With rows for 170 MHz from 8 MHz and from 24 MHz a board with a crystal of 8 MHz gets the first, a board without a crystal the one from HSI16, and one with 12 MHz is refused with the rows there are; frequency and tolerance come from the netlist; the longest start of the crystal is a limit of the startup."
bound = false
+++

Part of: The numbers of the STM32G474 that the flight and field boards read come from its documents.

Rules: 16.1.

Red test: quartzite-front::facts::a_row_for_another_crystal_is_not_taken.

Defect 114: `clock_plan` (facts/mod.rs) compares `sysclk` only. grow_node needs a crystal: its CAN bus allows a clock error of 0.49 to 0.98 percent (H-Q8), HSI16 has 1. The Nucleo has a crystal of 24 MHz. ~Y4YAXT1 (U-133) writes the netlist.
