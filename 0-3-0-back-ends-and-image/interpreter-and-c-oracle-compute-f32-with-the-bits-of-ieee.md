+++
id = "01MAP522BNRVFKDB8YT01ZPFAG"
title = "Interpreter and C oracle compute `f32` with the bits of IEEE 754"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:41Z"
updated = "2026-12-25T08:28:41Z"
idempotency_key = "plan-1-0-B-044"
aliases = ["plan B-044"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emit/src/cc.rs", "creates:crates/quartzite/quartzite-corpus/src/random.rs"]
scope = ["crates/quartzite/quartzite-lir/src/engine.rs", "crates/quartzite/quartzite-lir/src/verify.rs", "crates/quartzite/quartzite-lir/tests/interp.rs", "crates/quartzite/quartzite-emit/src/cc.rs", "crates/quartzite/quartzite-corpus/src/random.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z40PGA5CFA523ERQRGM8"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4J7GPAQS17JK33FFBKA"

[[acceptance]]
text = "Sum, product, quotient, root, comparison and conversion of `f32` give the same bits in both for 100,000 random pairs with zeros of both signs, subnormals, infinities and NaN; a NaN that an operation makes is 7fc00000. The random functions draw `f32` values."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 29.5.1; 9.1.

Red test: quartzite-lir::interp::f32_has_the_bits_of_ieee_754.

Rulings: B-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Rule LI7 forbids the float unit of the host and asks for a soft float that 1.0 does not have. `f32` of Rust is IEEE 754 on the three hosts, only the bits of a NaN are open: write the canonical one after each operation. No fused product and sum.
