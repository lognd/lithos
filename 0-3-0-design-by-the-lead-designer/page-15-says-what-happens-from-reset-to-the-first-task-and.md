+++
id = "01MAP53QQ4GK1987X9V9P0KCRW"
title = "Page 15 says what happens from reset to the first task, and where data, stack and stored records live"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5289A5J92GB7J3G03N8YF"
reporter = "logandapp"
created = "2026-12-25T08:29:36Z"
updated = "2026-12-25T08:45:25Z"
idempotency_key = "plan-1-0-L-028"
aliases = ["plan L-028"]
labels = ["1.0", "area-l", "creates:docs/spec/quartzite/1.0/**"]
scope = ["docs/spec/quartzite/README.md", "docs/spec/DECISIONS.md", "docs/spec/CODES.md", "docs/spec/quartzite/1.0/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4YS71TKKG5BVXB4WN3J26"

[[acceptance]]
text = "The page and ref/store.py are in the tree; the search over every history of cuts runs in CI in under a minute; the old pages on the topic say in their first line where the new one is, and the gates of the specification pass."
bound = false
+++

Rules: 1.0.

Red test: the gates of the specification.

Rulings H-Q7, H-Q10. The store rule and its search are the judge of ~ZSN1X9P (H-254) and ~PF0TRXK (H-259).
