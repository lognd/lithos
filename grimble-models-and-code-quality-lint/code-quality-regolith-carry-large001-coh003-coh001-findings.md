+++
id = "01MB94QKC19M0T23G14YYNHZZC"
title = "Code quality: regolith-carry LARGE001, COH003, COH001 findings"
type = "chore"
category = "done"
outcome = "done"
priority = "low"
class = "expedite"
points = 3
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:32Z"
updated = "2027-01-02T02:27:32Z"
idempotency_key = "split-W9V35W6-regolith-carry"
scope = ["crates/regolith/regolith-carry/**"]

[[acceptance]]
text = "Given regolith-carry, when frob check runs, then LARGE001 (src/carry.rs parse, 436 lines vs limit 400), COH003 (src/hashes.rs hash, self_hash) and COH001 (tests/accept.rs x3, tests/integrity.rs) no longer appear for those files, with no waiver for LARGE001, and regolith-carry tests still pass"
bound = true
+++

Split from ~W9V35W6. Fix or justify in code; do not waive to lower the count. Split parse into smaller functions for LARGE001. Lines may have moved; re-run frob check first.
