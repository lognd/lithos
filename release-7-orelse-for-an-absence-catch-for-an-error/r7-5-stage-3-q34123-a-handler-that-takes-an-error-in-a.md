+++
id = "01MANVHFPX12SDC39BBRWF7TSX"
title = "R7-5 stage 3: Q34123, a handler that takes an error in a periodic or interrupt context and does nothing (6 cases)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4C796FGBRSSRW640FYSH"
reporter = "logandapp"
created = "2026-12-25T05:42:19Z"
updated = "2026-12-31T16:09:03Z"
idempotency_key = "designer-r7-5"
labels = ["designer-r7", "standalone"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/qz/**", "crates/lithos/lithos-conformance/tests/corpus.rs"]

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[acceptance]]
text = "the 6 Q34123_* cases stand in conformance/quartzite, each refuse side has an empty handler in a periodic or interrupt context and each accept side returns"
bound = true

[[acceptance]]
text = "the 6 cases are registered pending, each with the reason that the front end does not build its items (emitter ticket R7-5b)"
bound = true
+++

Rule: the row of Q34123 in s32, decisions N14-Q176 and N14-M267. It asks two questions: is the context periodic or an interrupt handler, and does the body of the handler or of the arm have no statement and no value. Red tests: the cases.

Standalone: Release 7 of the designer: orelse for an absence, catch for an error
