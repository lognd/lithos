+++
id = "01MAP51WM95QK0NYXYKK40TB6W"
title = "A shift takes its count from a value, and a count past the width gives 0 or the sign"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:35Z"
updated = "2026-12-25T08:28:35Z"
idempotency_key = "plan-1-0-B-042"
aliases = ["plan B-042"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/tests/wide.rs", "crates/quartzite/quartzite-native/src/select.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NYSJ9N5FW6MT1CHHT4E"

[[acceptance]]
text = "`x << n` and `x >> n` for 8, 16, 32 and 64 bits and every count from 0 to 255 give the values of the interpreter on Thumb."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 29.5.1.

Red test: quartzite-native::wide::a_shift_by_every_count_agrees.

The core takes the low byte of the count and gives 0 from 32 on, the sign for `asr`: right for 32 bits, and for 8 and 16 bits when the value was extended first. 64 bits have three cases: under 32, 32 to 63, more.
