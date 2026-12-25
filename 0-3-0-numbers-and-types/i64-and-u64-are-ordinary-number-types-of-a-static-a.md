+++
id = "01MAP538SM17D3APVSJPRE628D"
title = "`i64` and `u64` are ordinary number types of a static, a parameter and a shared object"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:20Z"
updated = "2026-12-25T08:29:20Z"
idempotency_key = "plan-1-0-N-035"
aliases = ["plan N-035"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/fnlower.rs"]

[[links]]
kind = "blocked-by"
target = "01M9W5KTF9MTYBTM1R8Y70C7NT"

[[links]]
kind = "blocked-by"
target = "01MAP50PXKFNVM6WSR01VPXE3D"

[[links]]
kind = "blocked-by"
target = "01MAP517QCEZKMRGVXB702YKXK"

[[links]]
kind = "blocked-by"
target = "01MAP526QFM5HCCGMSJY4QQ1KC"

[[acceptance]]
text = "`static total: i64 = 0; total = total +| x;`, `total /_ 1000` and a function with an `i64` parameter and result build and equal exact arithmetic; `total + x` without a word is R25101 and offers `+|` and `+%`."
bound = false
+++

Part of: The operators on integers and fixed point numbers are complete.

Rules: 3.1.

Red test: quartzite-mid::fnlower::a_64_bit_total_is_exact.

`now()` is the first 64-bit value of every program. The sum of an `i64` and anything has a range of 65 bits, so the message has to name the way out.
