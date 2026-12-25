+++
id = "01MAP53PHEK5ZJZC7M6HMATHWQ"
title = "The README of grow_node has its registers, its CAN frames and what each failure does"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:35Z"
updated = "2026-12-25T08:29:35Z"
idempotency_key = "plan-1-0-D-147"
aliases = ["plan D-147"]
labels = ["1.0", "area-d"]
scope = ["examples/grow_node/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP537ADHKRTXH9XE9D88Z88"

[[acceptance]]
text = "A master can be written from the two tables alone. A third table has each failure, what the node does and how one sees it. The page runner types its commands."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_readme_of_grow_node.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).
