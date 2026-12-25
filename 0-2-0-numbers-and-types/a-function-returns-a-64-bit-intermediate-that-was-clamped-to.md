+++
id = "01MAP51TC6RB9FWYHPGFCWMV4H"
title = "A function returns a 64-bit intermediate that was clamped to 32 bits"
type = "bug"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:33Z"
updated = "2026-12-25T08:28:33Z"
idempotency_key = "plan-1-0-N-022"
aliases = ["plan N-022"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs"]

[[acceptance]]
text = "`fn f(a: i32) -> i32 { return (a + 1).to(i32, .sat); }` builds and gives 2147483647 for 2147483647 and 6 for 5."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 3.1.

Red test: quartzite-mid::fnlower::a_clamped_sum_is_one_word.

Today: `fn: a result of two words`. `FnOp::Sat` on an i64 node leaves the result in i64; settle it when its range fits 32 bits. One line, can be done at once.
