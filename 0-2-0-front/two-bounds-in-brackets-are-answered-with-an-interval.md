+++
id = "01MAP51RZ1CT8HDZ0J0B3KDFEZ"
title = "Two bounds in brackets are answered with an interval"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:31Z"
updated = "2026-12-25T08:28:31Z"
idempotency_key = "plan-1-0-F-143"
aliases = ["plan F-143"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv"]
scope = ["crates/quartzite/quartzite-front/src/items/tree.rs", "conformance/lithos/R10317_bracket_as_interval", "docs/spec/lithos/registry/spellings.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4YWER8FKP7WEX0X89EZ0F"

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "`limits: [-12V, 12V]`, `x within [0V, 3V]` and `x in [0, 5]` are R10317 at the bracket with `-12V..=12V` as the fix; `[1, 2, 3]` and `[v0, v1]` where a list stands stay lists."
bound = false
+++

Part of: Numbers, truth values and words are settled for 1.0.

Rules: lithos 3.4; quartzite 2.6, 11.

Red test: conformance/lithos/R10317_bracket_as_interval.

Codes: R10317.

The place decides: an interval position is one whose type is an interval. The case is a stub: write it.
