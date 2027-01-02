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
updated = "2027-01-02T08:54:02Z"
labels = ["gates"]
scope = ["design", "tools/layer_lint.py", "tools/tests/test_layer_lint.py"]

[[acceptance]]
text = "the gate reports 0 MDL000 findings (597 at filing) across the remaining models"
bound = true

[[acceptance]]
text = "each of the 227 old flows is written in the new form (sends, returns, only) or deleted because no code runs along it"
bound = true

[[acceptance]]
text = "all new flows are listed for one owner approval (ticket comment and report only; grimble approve is never run by the lane)"
bound = true

[[acceptance]]
text = "SYS013 errors are only unapproved new flows, except 2 undeclared test-only dev-dependency edges (qz tests -> cuprite-board, lithos-conformance) left for the owner; counts in design/migration_counts.txt"
bound = true

[[acceptance]]
text = "the new flows list is producible read-only (grimble approve flows --dry-run); the list itself is in a ticket comment, never approved by the lane"
bound = true

[[acceptance]]
text = "SYS013 has no undeclared error except the two test-only dev edges qz tests -> cuprite-board and qz tests -> lithos-conformance, which are filed as a follow-up (~1DHZZ7N); every other flow is declared"
bound = false
+++

Split note: later split per crate.
