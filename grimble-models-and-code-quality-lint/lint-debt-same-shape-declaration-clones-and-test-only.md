+++
id = "01M9VY57PDRC51V7K1F05R5CA8"
title = "Lint debt: same-shape declaration clones and test-only quartzite to cuprite edges"
type = "chore"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 3
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-15T04:07:50Z"
updated = "2026-12-25T06:39:32Z"
labels = ["debt"]
scope = ["crates/**"]
+++

Holds the DUP002 and SYS013 baseline entries of frob-baseline.toml. DUP002 hits are declarations and accessors of the same shape; SYS013 is a test-only edge the design model has no flow for yet. Stays open until both are removed.
