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
updated = "2027-01-02T18:23:09Z"
persona = "lithos compiler implementer"
capability = "full conformance cases for the planned lithos kernel stubs"
outcome_text = "behaviour is pinned by cases before code is written"
idempotency_key = "story-lithos-corpus"

[[acceptance]]
text = "Given the lithos corpus, when conformance_lint --allow-missing runs, then it exits 0; the M/R/T/P missing codes (5) each have a case dir or a recorded waiver; stub counts per letter are written in conformance/README.md and do not grow"
bound = false
+++
