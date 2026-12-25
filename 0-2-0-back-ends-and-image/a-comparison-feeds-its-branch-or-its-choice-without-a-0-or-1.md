+++
id = "01MAP50T4MFY4BKPJNMJGR1F54"
title = "A comparison feeds its branch or its choice without a 0 or 1 in between"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:00Z"
updated = "2026-12-25T08:28:00Z"
idempotency_key = "plan-1-0-B-035"
aliases = ["plan B-035"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-native/tests/select.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-native/tests/select.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[acceptance]]
text = "`icmp` that only the next `br` or `select` reads gives `cmp` and a conditional branch, or `it` and one move; a test against zero gives `cbz` or `cbnz` where it reaches. The loop that adds up an array of `u16` has at most 6 instructions in a turn, and random functions agree."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.1; 29.5.7.

Red test: quartzite-native::select::a_loop_over_an_array_has_six_instructions.

`icmp`, `ult`, `slt` and `eq` in thumb.rs make a bit in 3 to 6 instructions. Flags live only up to the next instruction that sets them: keep the pair together when values are placed. ARMv6-M has no `it`: a short branch there.
