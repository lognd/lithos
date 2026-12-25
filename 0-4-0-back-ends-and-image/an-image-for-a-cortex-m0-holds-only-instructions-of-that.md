+++
id = "01MAP5413GA997CZXC45STT43X"
title = "An image for a Cortex-M0+ holds only instructions of that core"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:45Z"
updated = "2026-12-25T08:29:45Z"
idempotency_key = "plan-1-0-B-061"
aliases = ["plan B-061"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-native/tests/v6m.rs"]
scope = ["crates/quartzite/quartzite-native/src/lib.rs", "crates/quartzite/quartzite-mc/src/layout.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-native/tests/v6m.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP50QFCWNEH9EK1951KR86F"

[[links]]
kind = "blocked-by"
target = "01MAP50T4MFY4BKPJNMJGR1F54"

[[links]]
kind = "blocked-by"
target = "01MAP526QFM5HCCGMSJY4QQ1KC"

[[links]]
kind = "blocked-by"
target = "01MAP53YM0PWSEYD7FF76TA0S5"

[[acceptance]]
text = "2,000 random functions agree between the interpreter and the Cortex-M0+ of the emulator. Every instruction in the image of a blink for the RP2040 has a row that LLVM assembles for thumbv6m; one that only ARMv7-M has stops the build as a defect of the tool."
bound = false
+++

Part of: Functions and images run on the Cortex-M0+ of an RP2040.

Rules: 29.1; 29.5.4.

Red test: quartzite-native::v6m::random_functions_agree_on_the_small_core.

No `it`, `cbz`, `movw`, `sdiv`, `smull` and no wide branch but `bl`; constants to 255, short offsets, eight low registers. Give each row its architectures. A branch out of reach goes round a `b`, a far one through `bl` with lr saved.
