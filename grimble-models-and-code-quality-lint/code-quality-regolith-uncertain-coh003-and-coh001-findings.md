+++
id = "01MB94QPQ9TDG3KJZ5KXRRFKNG"
title = "Code quality: regolith-uncertain COH003 and COH001 findings"
type = "chore"
category = "done"
outcome = "done"
priority = "low"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:36Z"
updated = "2027-01-02T01:25:04Z"
idempotency_key = "split-W9V35W6-regolith-uncertain"
scope = ["crates/regolith/regolith-uncertain/**"]

[[acceptance]]
text = "Given regolith-uncertain, when frob check runs, then COH003 (src/expr.rs witness) and COH001 (tests/units.rs, line 126 at filing) no longer appear, with no waiver, and regolith-uncertain tests still pass"
bound = true
+++

Split from ~W9V35W6. Lines may have moved; re-run frob check first.
