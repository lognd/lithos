+++
id = "01MB94QKVMTC3T6QMX4SX469A0"
title = "Code quality: regolith-num COH001 in tests/canonical.rs"
type = "chore"
category = "done"
outcome = "done"
priority = "low"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:33Z"
updated = "2027-01-01T20:05:10Z"
idempotency_key = "split-W9V35W6-regolith-num"
scope = ["crates/regolith/regolith-num/**"]

[[acceptance]]
text = "Given regolith-num, when frob check runs, then the COH001 finding in tests/canonical.rs (line 88 at filing) no longer appears, with no waiver, and regolith-num tests still pass"
bound = true
+++

Split from ~W9V35W6. Lines may have moved; re-run frob check first.
