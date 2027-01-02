+++
id = "01MB94QMA60R3G7MP8WVQ560ZC"
title = "Code quality: regolith-profile COH003 and COH001 findings"
type = "chore"
category = "done"
outcome = "done"
priority = "low"
class = "expedite"
points = 2
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:33Z"
updated = "2027-01-02T01:55:59Z"
idempotency_key = "split-W9V35W6-regolith-profile"
scope = ["crates/regolith/regolith-profile/**"]

[[acceptance]]
text = "Given regolith-profile, when frob check runs, then COH003 (src/iv.rs floor_p, ceil_p) and COH001 (src/iv.rs, tests/expm.rs, tests/routines.rs x2) no longer appear for those files, with no waiver, and regolith-profile tests still pass"
bound = true
+++

Split from ~W9V35W6. Lines may have moved; re-run frob check first.
