+++
id = "01MAP00QB2PTD7MC8T4NRGQCM5"
title = "gates: MDL000 migration of remaining models (597 findings)"
type = "task"
category = "in-progress"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2026-12-25T07:00:34Z"
updated = "2027-01-02T08:48:52Z"
labels = ["gates"]
scope = ["design", "tools/layer_lint.py", "tools/tests/test_layer_lint.py"]

[[acceptance]]
text = "the gate reports 0 MDL000 findings (597 at filing) across the remaining models"
bound = true

[[acceptance]]
text = "SYS013 has no error that a flow should answer"
bound = false

[[acceptance]]
text = "each of the 227 old flows is written in the new form (sends, returns, only) or deleted because no code runs along it"
bound = true

[[acceptance]]
text = "all new flows are listed for one owner approval (ticket comment and report only; grimble approve is never run by the lane)"
bound = false
+++

Split note: later split per crate.
