+++
id = "01MAP50NYSJ9N5FW6MT1CHHT4E"
title = "Values of 64 bits are compared, chosen, shifted by a constant, loaded and stored"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:27:56Z"
updated = "2026-12-25T08:27:56Z"
idempotency_key = "plan-1-0-B-038"
aliases = ["plan B-038"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs"]
scope = ["crates/quartzite/quartzite-mc/src/layout.rs", "conformance/quartzite/_toolchain/mc/thumb/vectors.tsv", "crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/tests/wide.rs", "crates/quartzite/quartzite-native/src/select.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[acceptance]]
text = "`a < b`, `a == b`, `select`, `a << 5`, `a >> 40` for both kinds, a load and a store of `i64` give the values of the interpreter at every corner and for 10,000 random functions; `n = (n + 1).to(u32, .wrap)` on a static `u32` is at most six instructions."
bound = false
+++

Part of: The values of a function live in registers, and a wrong register stops the build.

Rules: 29.5.1.

Red test: quartzite-native::wide::every_corner_of_64_bits_agrees.

`op64` in thumb.rs has sums, products and extensions only. A compare is `cmp` and `sbcs`, a shift by 32 or more a move and a shift. A half that nobody reads is dropped before values are placed, or each `u32` counter costs double. N-020 waits for it.
