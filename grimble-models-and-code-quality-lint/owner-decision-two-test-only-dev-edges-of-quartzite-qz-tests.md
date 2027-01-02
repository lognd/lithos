+++
id = "01MBASP1ZRA30Q4G0CR1DHZZ7N"
title = "owner decision: two test-only dev edges of quartzite qz tests have no flow"
type = "task"
category = "todo"
priority = "medium"
parent = "01MANYAM6EGPSFNBYF5PZJZV6B"
reporter = "logandapp"
created = "2027-01-02T08:53:56Z"
updated = "2027-01-02T08:54:02Z"
labels = ["owner-decision"]
scope = ["design"]

[[acceptance]]
text = "the owner chooses one of the three options and the two edges are declared or removed, SYS013 has no undeclared error"
bound = false
+++

Follow-up of ~NRGQCM5. Two SYS013 undeclared edges remain, both dev-dependencies of the quartzite qz tests: (a) qz tests -> cuprite-board: a flow cuprite.cuprite -> quartzite.quartzite would refute 'never cuprite flows to quartzite.quartzite' (CLAIM001). (b) qz tests -> lithos-conformance: the edge is not in the fence, so tools/layer_lint.py --model reports model_edge_unlisted. Choices, not decided here: 1) add the dev edges to the fence and except the claim; 2) drop the test dependencies; 3) other. Correction: the new-flow list in the comment on ~NRGQCM5 has 80 entries, the right count is 79 (it included lithos.conformance reads on quartzite, later removed... the model adds no such flow).
