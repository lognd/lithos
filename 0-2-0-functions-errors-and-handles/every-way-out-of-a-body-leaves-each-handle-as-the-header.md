+++
id = "01MAP50QRCMW95055098T0TQFB"
title = "Every way out of a body leaves each handle as the header says, and nothing the body owns is left over"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:27:57Z"
updated = "2026-12-25T08:27:57Z"
idempotency_key = "plan-1-0-E-404"
aliases = ["plan E-404"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/quartzite-front/**"]

[[links]]
kind = "blocked-by"
target = "01MAP50Q6RZD5K2CT0FBZZJ7F1"

[[acceptance]]
text = "The cases of Q43103, Q43104, Q43007 and Q43008 pass on both sides; the edit `errdefer f.lock();` of Q43103 turns its refused source into its accepted one; for every program of walks.txt without `within` the findings are those of the file."
bound = false
+++

Part of: A handle is never used after it is gone or in a wrong state, and every way out leaves what the header promises.

Rules: 19.1a Ways out of a body.

Red test: quartzite-mid::handle_walk::ways_out_agree_with_the_file.

Codes: Q43103 Q43007 Q43008.

Release 8, step 4. The cleanups are replayed at each way out, inner block first. `same` is one walk for each handle that has it and each state it can come in with; one walk for all is wrong.
