+++
id = "01MAP52MB1ZNJ30PP90FXDECS5"
title = "A slice carries its length: it is walked with `for` or asked with `get`"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:00Z"
updated = "2026-12-25T08:29:00Z"
idempotency_key = "plan-1-0-N-044"
aliases = ["plan N-044"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/slice.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/call.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "crates/quartzite/quartzite-front/src/typer/slice.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51XX5J3S1MB5TNVCJWKGD"

[[links]]
kind = "blocked-by"
target = "01MAP51ZRGPY5DQNNCVXSJ5DKJ"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[acceptance]]
text = "`fn crc(bytes: &[]u8) -> u16` takes `frame[0..6]`, `for b in bytes` needs no test and `bytes.get(i) orelse return 0` handles a wrong index; `bytes[i]` is Q45302 with both forms as the fix."
bound = false
+++

Part of: What a test proves is used, and nothing more.

Rules: 14.0; 23.1.

Red test: quartzite-mid::body::a_slice_is_never_read_past_its_end.

Rulings: N-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

No relation between two names is proved, so `for i in 0..s.len { s[i] }` stays refused, and the sentence of 3.1 that allows it goes.
