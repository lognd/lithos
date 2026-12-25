+++
id = "01MA6P96HYQ6YHA3RZV5V5F33Z"
title = "Add tools/preland.sh single pre-land gate script"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-19T08:21:50Z"
updated = "2026-12-25T06:47:27Z"
scope = ["tools/preland.sh", "tools/tests/preland_red.sh", "tools/tests/test_preland_matches_ci.py", "tools/README.md", "docs/build.md", "changelog.d/**"]

[[acceptance]]
text = "tools/preland.sh runs the ci.yml command lines in CI order, one PASS/FAIL line per step, exits nonzero unless every planned step ran and passed; tools/tests/preland_red.sh shows it fails closed; test_preland_matches_ci.py guards ci.yml drift"
bound = true
+++
