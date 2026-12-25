+++
id = "01MAP4YWQXBY3QB02QBYK2MESB"
title = "Page 07 and its reference say where a handle is and in which state"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YRS8PHQYZXK6C5TFFD6S"
reporter = "logandapp"
created = "2026-12-25T08:26:57Z"
updated = "2026-12-25T08:26:57Z"
idempotency_key = "plan-1-0-L-024"
aliases = ["plan L-024"]
labels = ["1.0", "area-l", "creates:docs/spec/quartzite/1.0/**"]
scope = ["docs/spec/quartzite/README.md", "docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/quartzite/1.0/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YS71TKKG5BVXB4WN3J26"

[[acceptance]]
text = "The page, ref/handles.py with its vectors in six groups, the proof and the second program are in the tree; `python3 -I handles.py --check handles.txt` passes in CI."
bound = false
+++

Rules: 1.0.

Red test: the gates of the specification.

It takes the place of Release 8, which an audit sent back. E-401 to E-406 build it.
