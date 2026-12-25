+++
id = "01M9VDAJF5F9D9HXJTGQPAT0HN"
title = "Grammar: authors get the temporal layer accepted only where the spec allows it"
type = "story"
category = "done"
outcome = "wont-fix"
priority = "medium"
points = 5
parent = "01MANYANZPQEQ1F4FWZA86WV4M"
reporter = "logandapp"
created = "2026-12-14T23:13:39Z"
updated = "2026-12-25T08:31:16Z"
persona = "lithos source author"
capability = "temporal forms accepted only in their context"
outcome_text = "misplaced forms are refused with a diagnostic"
idempotency_key = "story-temporal-context"

[[acceptance]]
text = "Given a source file using a temporal form, when both tools/grammar engines check it, then it is accepted inside the temporal context and refused outside it (N14-L312)"
bound = false
+++
