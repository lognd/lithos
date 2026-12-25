+++
id = "01MAP526QFM5HCCGMSJY4QQ1KC"
title = "A 64-bit value is an argument, a result, a product and a quotient like a 32-bit one"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:46Z"
updated = "2026-12-25T08:28:46Z"
idempotency_key = "plan-1-0-B-041"
aliases = ["plan B-041"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-rt/src/helpers.rs"]
scope = ["crates/quartzite/quartzite-rt/src/lib.rs", "crates/quartzite/quartzite-native/tests/wide.rs", "crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-rt/src/helpers.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NYSJ9N5FW6MT1CHHT4E"

[[acceptance]]
text = "`u64 / u64`, `i64 % i64`, `i64 * i64` and functions that take and return them give the values of the interpreter at every corner and for 10,000 random functions; a zero divisor traps at its site. The division ends after at most 64 rounds, and this bound is in the record."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 29.5.1; 29.5.5.

Red test: quartzite-native::wide::a_64_bit_quotient_agrees.

Division is a function in the low-level form in one helper unit, so image check, stack bound and longest path see it like any other. Take `udiv` when both fit into 32 bits. A pair starts at an even register (AAPCS).
