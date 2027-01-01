+++
id = "01MB94QN7HTTS87C6Q10HSTDEY"
title = "Code quality: regolith-sym COH001 in tests/sym.rs"
type = "chore"
category = "in-progress"
priority = "low"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:34Z"
updated = "2027-01-01T20:12:59Z"
idempotency_key = "split-W9V35W6-regolith-sym"
scope = ["crates/regolith/regolith-sym/**"]

[[acceptance]]
text = "Given regolith-sym, when frob check runs, then the COH001 finding in tests/sym.rs (line 566 at filing) no longer appears, with no waiver, and regolith-sym tests still pass"
bound = false
+++

Split from ~W9V35W6. Lines may have moved; re-run frob check first.
