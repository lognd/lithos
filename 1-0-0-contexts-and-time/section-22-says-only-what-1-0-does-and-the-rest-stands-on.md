+++
id = "01MAP55S0PC9WXJ0YABV7HECZA"
title = "Section 22 says only what 1.0 does, and the rest stands on the page Later with its ids"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54WWTRTK8JPKQN9NK9TKM"
reporter = "logandapp"
created = "2026-12-25T08:30:43Z"
updated = "2026-12-25T08:30:43Z"
idempotency_key = "plan-1-0-C-165"
aliases = ["plan C-165"]
labels = ["1.0", "area-c"]
scope = ["docs/spec/quartzite/04_execution_model/s22_*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP52GFEVV4H8TNSGG7FSGXV"

[[links]]
kind = "blocked-by"
target = "01MAP546Z966P7JWZP7GEP1PNY"

[[acceptance]]
text = "Section 22 holds the arrow table with vector, trigger, signal and stream, one rule for edges and one for level lines. The `source` item, storm clauses, `remask`, chains and `in sleep(..)` stand on the page Later. Every example of the section passes `lithos check`."
bound = false
+++

Part of: Sections 20 to 22 and the cases of this area say what 1.0 does and nothing else.

Rules: 22.

Red test: none: tools/gates.py and the job that checks every example of a page.

About 35 KB today, 19 KB of them level sources. The cards B22.1 to B22.5 stay where their error still exists in 1.0.
