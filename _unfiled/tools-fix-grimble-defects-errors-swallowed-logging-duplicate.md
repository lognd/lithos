+++
id = "01M9PGQB6FD79WCZ6FWPB0CAZW"
title = "tools: fix grimble defects (errors swallowed, logging, duplicate blocks, cap grants)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-13T01:36:51Z"
updated = "2026-12-25T06:35:20Z"
labels = ["creates:changelog.d/**", "creates:COMMS/_log.sh"]
scope = ["tools/**", "grimble.toml", "COMMS/frob_pipe.sh", "design/caps/repo_support.grmb", "conformance/lithos/_fixtures/slice_prep/prep.py", "changelog.d/**", "COMMS/_log.sh"]

[[acceptance]]
text = "grimble check reports no ERR003, LOG002, CAP001 in owned paths and no LOG001 outside the verbatim gate copy; tools tests and gates unchanged"
bound = true
+++
