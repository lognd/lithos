+++
id = "01MB94QNPW96G6E5QJM5SRP4KF"
title = "Code quality: regolith-syntax DUP001 in src/check.rs"
type = "chore"
category = "done"
outcome = "wont-fix"
priority = "low"
class = "expedite"
points = 2
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:35Z"
updated = "2027-01-02T02:36:05Z"
idempotency_key = "split-W9V35W6-regolith-syntax"
scope = ["crates/regolith/regolith-syntax/**"]

[[acceptance]]
text = "Given regolith-syntax, when frob check runs, then the DUP001 finding in src/check.rs (3 copies of a 63-token block, line 248 at filing) no longer appears, with no waiver, and regolith-syntax tests still pass"
bound = false
+++

Split from ~W9V35W6. Factor the repeated block into one helper. Lines may have moved; re-run frob check first.
