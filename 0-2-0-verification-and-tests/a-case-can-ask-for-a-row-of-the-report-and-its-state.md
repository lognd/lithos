+++
id = "01MAP51PDGKDB1RKQRM65WKJ5D"
title = "A case can ask for a row of the report and its state"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:29Z"
updated = "2026-12-25T08:28:29Z"
idempotency_key = "plan-1-0-V-097"
aliases = ["plan V-097"]
labels = ["1.0", "area-v", "creates:conformance/lithos/report_rows/**"]
scope = ["crates/lithos/lithos-conformance/src/stanza.rs", "crates/lithos/lithos-conformance/src/judge.rs", "conformance/README.md", "conformance/lithos/report_rows/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP50190B0Z6WFAN4B44KND3"

[[acceptance]]
text = "A stanza with a `[[report]]` entry of row and state passes when report.json has that row in that state, and fails with both states when it has not. Five cases use it, one for each of proved, tested, assumed, open and failed."
bound = false
+++

Part of: Every case of the corpus runs and is scored.

Rules: lithos 11.11; 27.4.

Red test: lithos-conformance::score::a_report_row_in_another_state_fails_the_case.

Rulings: V-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Without this a wrong PROVED is never seen by the corpus: refusals have cases, accepted programs do not. The stanza lint of CI has to know the new entry.
