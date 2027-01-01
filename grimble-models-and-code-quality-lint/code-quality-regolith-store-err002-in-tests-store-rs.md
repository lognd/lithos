+++
id = "01MB94QMR906C8349DCZMR7RBZ"
title = "Code quality: regolith-store ERR002 in tests/store.rs"
type = "chore"
category = "done"
outcome = "done"
priority = "low"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:34Z"
updated = "2027-01-01T21:13:08Z"
idempotency_key = "split-W9V35W6-regolith-store"
scope = ["crates/regolith/regolith-store/**"]

[[acceptance]]
text = "Given regolith-store, when frob check runs, then the ERR002 finding in tests/store.rs (line 13 at filing) no longer appears, with no waiver, and regolith-store tests still pass"
bound = true
+++

Split from ~W9V35W6. Lines may have moved; re-run frob check first.
