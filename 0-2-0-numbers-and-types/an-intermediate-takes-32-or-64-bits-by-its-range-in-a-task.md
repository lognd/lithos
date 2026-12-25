+++
id = "01MAP517QCEZKMRGVXB702YKXK"
title = "An intermediate takes 32 or 64 bits by its range, in a task as in a function"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:14Z"
updated = "2026-12-25T08:28:14Z"
idempotency_key = "plan-1-0-N-020"
aliases = ["plan N-020"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs", "conformance/lithos/R25101_intermediate_over_64*/**", "conformance/quartzite/R25101_intermediate_over_64*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP50NYSJ9N5FW6MT1CHHT4E"

[[acceptance]]
text = "`n = (n + 1).to(u32, .wrap);`, `n = n +% 1;`, `n % 2 == 0` on a `u32`, `i32 * i32` and `u32 - u32` before a `.to` build and equal exact arithmetic at every corner; a range past 64 bits is R25101."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1.

Red test: quartzite-mid::fnlower::a_u32_counter_is_exact.

Codes: R25101.

The first counter a newcomer writes is exit 3 today: `an intermediate of 1..=4294967296; this toolchain computes in 32 bits` (body.rs `checked_num`). The accept side of R25101 uses `mul_div`: write it with `.div(..)`.
