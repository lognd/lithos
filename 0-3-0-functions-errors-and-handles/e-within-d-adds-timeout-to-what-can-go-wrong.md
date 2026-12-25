+++
id = "01MAP53JY21FXFTXGNRGZMHGZM"
title = "`e within d` adds `Timeout` to what can go wrong"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:31Z"
updated = "2026-12-25T08:29:31Z"
idempotency_key = "plan-1-0-E-036"
aliases = ["plan E-036"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/tests/outcome.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP50103KYP0X8G599HNQHVM"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[acceptance]]
text = "`batt.read() within 2ms` has the type of the reading with `Timeout` in its set, `?T` becomes `?T!Timeout`, a set that has it stays as it is, and a plain `T` becomes `T!Timeout`; without a handler it is Q45801."
bound = false
+++

Part of: An outcome is one flat value from the function that returns it to the place that handles it.

Rules: 21.1; 23.1.

Red test: quartzite-front::outcome::a_time_limit_adds_timeout_to_the_set.

`within d` binds tighter than `try`, `orelse` and `catch` (grammar: deadline inside propagate). Program 3 of First programs and the gaps file of quad_fc write it behind a reading. The type is here, the timer is area C.
