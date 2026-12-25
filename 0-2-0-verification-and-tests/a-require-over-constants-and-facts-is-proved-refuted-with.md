+++
id = "01MAP51E0X989HA13ZW8ERCQ7Z"
title = "A `require` over constants and facts is proved, refuted with both values, or unproved by name"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:20Z"
updated = "2026-12-25T08:28:20Z"
idempotency_key = "plan-1-0-V-077"
aliases = ["plan V-077"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-front/src/items/claims.rs", "crates/quartzite/quartzite-front/tests/claims.rs", "crates/quartzite/qz/src/claims.rs", "conformance/quartzite/Q26201_require_refuted/**", "conformance/quartzite/Q26202_require_unproved/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNC9QP865W9FBA735JFN"

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[links]]
kind = "blocked-by"
target = "01MAP50VP1GYH49NHSGD1ZK3VT"

[[acceptance]]
text = "`require two: 1 + 1 == 3;` is Q26201 at 1:1 with both sides printed; today it passes with exit 0. A `require` that reads a value which no check can bound is Q26202 and names that value; one that holds is a proved row of the report."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4.

Red test: conformance/quartzite/Q26201_require_refuted.

Codes: Q26201 Q26202.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The full case of Q26201 uses `tf<s>`, which 1.0 does not have: write it with times and sizes. `qz check` prints `claims are read, not proved` and goes on; that line has to go.
