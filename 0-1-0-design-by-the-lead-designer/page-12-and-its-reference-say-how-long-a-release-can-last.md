+++
id = "01MAP4ZF5C9Q81QJ3QYHTV3542"
title = "Page 12 and its reference say how long a release can last"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YRS8PHQYZXK6C5TFFD6S"
reporter = "logandapp"
created = "2026-12-25T08:27:16Z"
updated = "2026-12-25T08:27:16Z"
idempotency_key = "plan-1-0-L-011"
aliases = ["plan L-011"]
labels = ["1.0", "area-l", "creates:docs/spec/quartzite/1.0/**"]
scope = ["docs/spec/quartzite/README.md", "docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/quartzite/1.0/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YS71TKKG5BVXB4WN3J26"

[[acceptance]]
text = "The page, ref/response_times.py with its 409 vectors, the proof and the executor are in the tree; `python3 -I response_times.py --check response_times.txt` passes in CI."
bound = false
+++

Rules: 1.0.

Red test: the gates of the specification.

This is Release 6 in its small form. It takes the place of 21.3 for 1.0.
