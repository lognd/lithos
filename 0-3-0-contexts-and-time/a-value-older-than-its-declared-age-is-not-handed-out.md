+++
id = "01MAP52Q7Q2KRPAV1QTYHGR82X"
title = "A value older than its declared age is not handed out"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:02Z"
updated = "2026-12-25T08:29:02Z"
idempotency_key = "plan-1-0-C-065"
aliases = ["plan C-065"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/age.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/age.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNXPKHMVRG0NZQMC3X5B"

[[links]]
kind = "blocked-by"
target = "01MAP51YKDD7KM8H9RAFVGCJE8"

[[links]]
kind = "blocked-by"
target = "01MAP52J9C8FF5Z1QKB7W27DHC"

[[acceptance]]
text = "`shared fix: Fix = .. age ..=200ms;` makes `f.get()` give none before the first write and when the value may be older than 200 ms, for every writer. With the tick T the value is given only while count - stamp <= d/T - 1."
bound = false
+++

Part of: Data that contexts share is whole, fresh and touched for a bounded time.

Rules: 21.5.

Red test: quartzite-mid::age.rs::an_old_value_is_none.

Codes:  Q34801.

Rulings: C-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

`orelse return` after `get()` in quad_fc and apogee_fc is dead code today (N14-Q291). The stamp is written with the value in one masked region. A 32-bit count wraps after 49.7 days at 1 kHz: use the 64-bit one.
