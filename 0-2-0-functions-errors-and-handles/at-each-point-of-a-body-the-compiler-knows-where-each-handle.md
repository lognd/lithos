+++
id = "01MAP50Q6RZD5K2CT0FBZZJ7F1"
title = "At each point of a body the compiler knows where each handle is, and refuses a use of one that is gone or in a wrong state"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP50P7JCC24TPS7VQ33F53G"
reporter = "logandapp"
created = "2026-12-25T08:27:57Z"
updated = "2026-12-25T08:27:57Z"
idempotency_key = "plan-1-0-E-403"
aliases = ["plan E-403"]
labels = ["1.0", "area-e", "creates:crates/quartzite/quartzite-mid/tests/data/walks.txt", "creates:crates/quartzite/quartzite-mid/tests/handle_walk.rs"]
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/tests/data/walks.txt", "crates/quartzite/quartzite-mid/tests/handle_walk.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YXZ0DJGW87X5HHTV6ZGQ"

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[links]]
kind = "blocked-by"
target = "01MAP50PMXZN2JQQ7GN2QF1MVF"

[[acceptance]]
text = "The cases of Q43101 and Q43005 and Q43007_handle_not_given_back__name_filled_again pass on both sides; for every program of walks.txt the findings Q43101 and Q43005 are those of the file, at the same places."
bound = false
+++

Part of: A handle is never used after it is gone or in a wrong state, and every way out leaves what the header promises.

Rules: 19.1a Where a handle is; Calls.

Red test: quartzite-mid::handle_walk::uses_agree_with_the_file.

Codes: Q43101 Q43005.

Release 8, step 3. A forward walk: one map from names to sets of states or gone, union where paths join, a loop until nothing grows. Judge: check/handles.py. A call that the table of ~HTV6ZGQ (E-056) does not know stops as not built and is never passed over.
