+++
id = "01MAN7Z99881EYHBWX7VQB4GZ4"
title = "qz and quartzite-lir: stop discarding fallible results (ERR002); a lost stderr write exits 2"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 1
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-25T00:00:21Z"
updated = "2026-12-25T06:49:34Z"
labels = ["standalone"]
scope = ["crates/quartzite/qz", "crates/quartzite/quartzite-lir"]

[[acceptance]]
text = "frob check reports no ERR002 in crates qz and quartzite-lir; a qz build whose stderr cannot be written exits >= 2 (test a_build_whose_stderr_cannot_be_written_exits_2_or_more)"
bound = true
+++

Standalone: check-finding cleanup, no epic
