+++
id = "01MAP520XQQ3GRZ2RH0BM74W1W"
title = "A time limit is a way out of every wait below it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:40Z"
updated = "2026-12-25T08:28:40Z"
idempotency_key = "plan-1-0-E-405"
aliases = ["plan E-405"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/quartzite-front/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1CN1N10WHK3P5578J0Z"

[[links]]
kind = "blocked-by"
target = "01MAP50QRCMW95055098T0TQFB"

[[acceptance]]
text = "The cases of Q43009, Q43103__stopped_wait, Q43103__lock_block and Q43104__cancelled pass on both sides; for every program of walks.txt the findings are those of the file; a test with three functions, the outermost call under `within`, finds the wait two calls below."
bound = false
+++

Part of: A handle is never used after it is gone or in a wrong state, and every way out leaves what the header promises.

Rules: 19.1a Ways out of a body; Calls.

Red test: quartzite-mid::handle_walk::all_agree_with_the_file.

Codes: Q43009.

Release 8, step 5. A function can be stopped when it waits and some call of it is under `within` or stands in a function that can be stopped: a fixpoint over the calls. A version that looked at direct calls only passed 15,862 random programs.
