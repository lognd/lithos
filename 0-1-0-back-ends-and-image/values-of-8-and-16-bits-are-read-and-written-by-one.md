+++
id = "01MAP4ZJTM03SZJ7BWTX4X67K2"
title = "Values of 8 and 16 bits are read and written by one instruction each, signed ones with their sign"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:20Z"
updated = "2026-12-25T08:27:20Z"
idempotency_key = "plan-1-0-B-021"
aliases = ["plan B-021"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/tests/memory.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-lir/src/interp.rs", "crates/quartzite/quartzite-native/tests/memory.rs"]

[[acceptance]]
text = "`load i16` and `store i16` are `ldrh` and `strh`; a load that is then extended is `ldrsh`, `ldrsb`, `ldrh` or `ldrb` alone; a table of `u16` in flash is read at each index. An access at an address that is no multiple of its width stops the interpreter and the emulator."
bound = false
+++

Part of: Every operation of the first programs has its instruction on Thumb.

Rules: 29.5.1; 29.5.7.

Red test: quartzite-native::memory::a_table_of_u16_in_flash_is_read.

`op` in thumb.rs refuses 16 bits. The address of a `rodata` item works already (pool word, abs32). A Cortex-M0+ faults on a word at an odd address, so the rule holds everywhere; a field at an odd offset is read byte by byte by the lowering.
