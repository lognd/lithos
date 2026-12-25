+++
id = "01M9PKQ4780SAJ714T5QG50J2N"
title = "Models: classify grimble check findings, fix model defects, planned markers, ch14 layers"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-13T02:29:09Z"
updated = "2026-12-25T06:35:36Z"
scope = ["design/caps/repo_support.grmb", "design/model.grmb", "design/requirements.grmb", "design/usecases/lithos.grmb", "tools/arch_to_grmb.py", "tools/tests/test_arch_to_grmb.py"]

[[acceptance]]
text = "arch_to_grmb is a bootstrap that refuses to overwrite the authored model (N14-L311); its tests pass"
bound = true

[[acceptance]]
text = "the code model passes layer_lint --model against the 14.2.2 fence"
bound = true

[[acceptance]]
text = "every design/*.grmb file is in grimble fmt normal form"
bound = true
+++
