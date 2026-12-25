+++
id = "01MAN55X7HKC2R66BV0AV74MPP"
title = "cup: handle discarded fallible results (ERR001/ERR002)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-24T23:11:33Z"
updated = "2026-12-25T06:49:32Z"
labels = ["standalone"]
scope = ["crates/cuprite/cup/**"]

[[acceptance]]
text = "frob check reports no ERR001/ERR002 in crates/cuprite/cup and the cup cli tests pass"
bound = true
+++

Standalone: dispatcher serial lane finding cleanup
