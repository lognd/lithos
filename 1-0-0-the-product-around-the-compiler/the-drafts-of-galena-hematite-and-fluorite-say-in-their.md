+++
id = "01MAP56117127XJ13PQTKWE3QN"
title = "The drafts of galena, hematite and fluorite say in their first line that 1.0 has none of it"
type = "chore"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:51Z"
updated = "2026-12-25T08:30:51Z"
idempotency_key = "plan-1-0-D-287"
aliases = ["plan D-287"]
labels = ["1.0", "area-d"]
scope = ["docs/spec/galena/README.md", "docs/spec/hematite/README.md", "docs/spec/fluorite/README.md", "docs/spec/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP55T6T75T26XSDA3TMX61M"

[[acceptance]]
text = "The three README files begin with the sentence, the README of the repository names quartzite and cuprite only, `lithos help` has no verb and the workspace no crate of theirs."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: 1.0/00_scope.md 6 cut 8.

Red test: tools/tests/test_run_page.py::test_drafts_are_marked.
