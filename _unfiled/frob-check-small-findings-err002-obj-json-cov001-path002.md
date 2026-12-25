+++
id = "01MANCXM9SAWGW3RP1C91CJ8EF"
title = "frob check: small findings (ERR002 obj json, COV001, PATH002, LOG001, DEAD001, DUP001, DRIFT001, LARGE001)"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 1
reporter = "logandapp"
created = "2026-12-25T01:26:50Z"
updated = "2026-12-25T01:26:56Z"
labels = ["standalone", "creates:crates/quartzite/quartzite-obj", "creates:docs"]
scope = ["crates/quartzite/quartzite-obj", "docs"]

[[acceptance]]
text = "the listed frob check findings are gone with tests; behaviour fails closed"
bound = false
+++

Standalone: serial lane cleanup of check findings
