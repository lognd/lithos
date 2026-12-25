+++
id = "01MAP5089QDM69P19NY7ARC7YS"
title = "Seven wrong sentences of sections 20 and 21 and of the word registry are right"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YY7K3WZQSGJBCCN2R10N"
reporter = "logandapp"
created = "2026-12-25T08:27:42Z"
updated = "2026-12-25T08:27:42Z"
idempotency_key = "plan-1-0-C-161"
aliases = ["plan C-161"]
labels = ["1.0", "area-c"]
scope = ["docs/spec/quartzite/04_execution_model/s20_*/**", "docs/spec/quartzite/04_execution_model/s21_*/**", "docs/spec/lithos/registry/keywords.tsv"]

[[acceptance]]
text = "Right are: the forms of `tick` in the registry; when a lower context resumes; `commit at` is no known delay (it is between zero and one period); deadline order is the order used, not the best one; not every runtime entry is a claim; `lock` is a statement; why a context is blocked at most once."
bound = false
+++

Part of: Sections 20 to 22 and the cases of this area say what 1.0 does and nothing else.

Rules: 20.0; 20.1; 20.4; 21.1; 21.2.

Red test: none: tools/gates.py stays green, and a search for each old sentence finds nothing.

Places: keywords.tsv l.235; 20.0 l.5; 20.1 l.17 and l.37; first page of 20.4 l.4; 21.1 l.3; 21.2 l.7. Text only, no rule changes. Deadline order is not optimal when a task waits or a section blocks it.
