+++
id = "01M9PF0MDMS644AWBCA0ZHN9E8"
title = "Grimble use-case model and V-model rework (r2 audits): real evidence links, design levels, 0.1 verbs, recovery flows"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 8
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-13T01:06:58Z"
updated = "2026-12-25T06:35:18Z"
labels = ["creates:tools/verify_links.py", "creates:tools/tests/test_verify_links.py"]
scope = ["design/requirements.grmb", "design/usecases/**", "tools/verify_links.py", "tools/tests/test_verify_links.py"]

[[acceptance]]
text = "tools/verify_links.py resolves every verified_by selector in design/requirements.grmb and design/usecases/ and exits 0: each selector resolves to a real file (and fn) or carries an explicit planned marker"
bound = true
+++
