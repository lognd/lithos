+++
id = "01MAP50QFCWNEH9EK1951KR86F"
title = "Constants and offsets stand inside the instructions that use them"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:27:57Z"
updated = "2026-12-25T08:27:57Z"
idempotency_key = "plan-1-0-B-034"
aliases = ["plan B-034"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-native/tests/select.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-native/tests/select.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[acceptance]]
text = "`x + 1`, `x & 255`, `x < 100`, a field at offset 20 and `a[i]` for elements of 1, 2 and 4 bytes are one instruction each. Of the 845 constants of bldc_esc at most 150 are loaded from a pool or moved into a register; random functions agree."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.1; 29.5.7.

Red test: quartzite-native::select::an_index_is_one_load.

Rows to add: three-operand add and sub with a small constant, the wide forms with a modified constant, movw, movt, load and store with register and shift. A constant that one instruction can hold is given no register at all.
