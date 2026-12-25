+++
id = "01MAP51CJRGTJ37NWBDVR7KTE0"
title = "A statement that does nothing is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:19Z"
updated = "2026-12-25T08:28:19Z"
idempotency_key = "plan-1-0-F-096"
aliases = ["plan F-096"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/regolith/regolith-syntax/src/check.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YTP0EZTCGCMJ4P806389"

[[links]]
kind = "blocked-by"
target = "01MAP50103KYP0X8G599HNQHVM"

[[acceptance]]
text = "`on == not on;`, `5;`, `led;` and `a + b;` are refused at the statement; the first says `on = not on;`. A call, a store, a jump and `_ = r.lost;` stay statements."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 2.0.

Red test: quartzite-front::items::a_statement_that_does_nothing_is_refused.

Rulings: F-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`==` for `=` is the classic slip of C. No code of the registry covers it (F-Q3; register it here, with its full case), and the grammar accepts all four lines.
