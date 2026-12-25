+++
id = "01M9VDAJ5CV02SHXFX08AD5ZPS"
title = "Lithos conformance corpus: the planned kernel cases exist as full cases"
type = "story"
category = "todo"
priority = "medium"
points = 8
parent = "01MANYAGY7404HZ50B42FNR0SC"
reporter = "logandapp"
created = "2026-12-14T23:13:38Z"
updated = "2026-12-25T06:39:06Z"
persona = "lithos compiler implementer"
capability = "full conformance cases for the planned lithos kernel stubs"
outcome_text = "behaviour is pinned by cases before code is written"
idempotency_key = "story-lithos-corpus"

[[acceptance]]
text = "Given the planned lithos M/R/T/P case stubs, when conformance_lint runs with --allow-missing, then each stub is a full case or its gap is recorded and the lint passes"
bound = false
+++
