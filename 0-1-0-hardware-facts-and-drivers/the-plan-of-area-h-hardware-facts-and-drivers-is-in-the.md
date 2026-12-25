+++
id = "01MAP4YRGCE4EFCCC8807TC6Z7"
title = "The plan of area H (hardware facts and drivers) is in the ledger"
type = "chore"
category = "done"
outcome = "wont-fix"
priority = "high"
points = 1
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:26:53Z"
updated = "2026-12-25T08:45:35Z"
idempotency_key = "plan-1-0-H-000"
aliases = ["plan H-000"]
labels = ["1.0", "area-h"]
scope = ["docs/spec_review/plan_1_0/**"]

[[acceptance]]
text = "A newer PLAN.tsv has the tickets of area H, and a run of file_plan.py has put them in the place of this one: no ticket waits for it any more."
bound = false
+++

Rules: README of the plan.

Red test: file_plan.py names no ticket that waits for H-000.

Not for a worker: the designer sends the newer plan. Tickets that wait for this one need a driver, a part file or a block file of area H; the text of their need is known and becomes a blocker with the next plan.
