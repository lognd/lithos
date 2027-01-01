+++
id = "01MB94QJXTZBP4DTGWNPQ6CAHH"
title = "LOG001: register lithos-conformance log.rs in frob.toml [log] modules"
type = "chore"
category = "todo"
priority = "low"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-01T17:28:32Z"
updated = "2027-01-01T17:28:32Z"
idempotency_key = "split-W9V35W6-lithos-conformance"
scope = ["frob.toml"]

[[acceptance]]
text = "Given frob.toml [log] modules lists crates/lithos/lithos-conformance/src/log.rs, when frob check runs, then the three LOG001 findings for that file (lines 14, 32, 40 at filing) no longer appear"
bound = false
+++

Split from ~W9V35W6. Config-only: add crates/lithos/lithos-conformance/src/log.rs to [log] modules in frob.toml. Do not rewrite the logging layer. No waiver. Lines may have moved; re-run frob check first.
