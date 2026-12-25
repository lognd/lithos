+++
id = "01MAP4YVB89916B99GF7X6D82W"
title = "One table says for each operation and width which processor has code for it, and a test keeps it true"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:26:56Z"
updated = "2026-12-25T08:26:56Z"
idempotency_key = "plan-1-0-B-012"
aliases = ["plan B-012"]
labels = ["1.0", "area-b", "creates:conformance/quartzite/_toolchain/ops.tsv", "creates:crates/quartzite/quartzite-native/tests/ops.rs"]
scope = ["crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-mc/src/lib.rs", "conformance/quartzite/_toolchain/ops.tsv", "crates/quartzite/quartzite-native/tests/ops.rs"]

[[acceptance]]
text = "`ops.tsv` has one row for each operation, width and processor, with `built` or the reason. The test lowers a function of this one operation and fails when row and back end disagree. An instruction row without a meaning in the emulator, an effect in the image check or a class of cycles fails too."
bound = false
+++

Part of: A wrong instruction is found by a program that does not share our tables.

Rules: 29.5.1; 29.5.4.

Red test: quartzite-native::ops::the_table_says_what_is_built.

Refused today: floats, `.sat` and `.trap` of add, sub, mul, a shift by a register, 16-bit loads and stores, most of i64, call_set, sp_set, barrier. `PLAIN_ROWS`, `eff_of` and `classify` in stage9.rs are lists that each new row has to enter.
