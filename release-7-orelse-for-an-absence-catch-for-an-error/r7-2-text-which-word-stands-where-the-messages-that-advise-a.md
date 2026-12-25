+++
id = "01MANVGVCF76BE642FAR3CW9PK"
title = "R7-2 text: which word stands where, the messages that advise a handler, Q20324 (rows R7-02 to R7-04, 30 cases)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 2
parent = "01MANY4C796FGBRSSRW640FYSH"
reporter = "logandapp"
created = "2026-12-25T05:41:58Z"
updated = "2026-12-25T12:59:56Z"
idempotency_key = "designer-r7-2"
labels = ["designer-r7", "standalone", "creates:conformance/quartzite/Q20324_*/**", "creates:conformance/quartzite/Q25815_outcome_op_on_non_outcome__after_block/**"]
scope = ["docs/spec/quartzite/**", "docs/spec/galena/6_2_type_spine.md", "docs/spec/lithos/03_syntax/**", "docs/spec/lithos/11_testing/11_4_scenarios_worlds_faults.md", "docs/spec/CODES.md", "docs/spec/DECISIONS.md", "conformance/quartzite/Q15801_*/**", "conformance/quartzite/Q25805_*/**", "conformance/quartzite/Q29903_*/**", "conformance/quartzite/Q34123_*/**", "conformance/quartzite/Q34242_*/**", "conformance/quartzite/_pending/Q34123_error_dropped_on_return/**", "crates/quartzite/qz/tests/spelling_cases.rs", "conformance/quartzite/Q20324_*/**", "conformance/quartzite/Q25815_outcome_op_on_non_outcome__after_block/**"]

[[links]]
kind = "blocked-by"
target = "01MANVGM6GYTVBSM267P8MJS9G"

[[acceptance]]
text = "hunks_r7.py apply <root> 2 and rows_r7.py apply <root> 2 ran on the tree; the spec gates and the grammar gate pass"
bound = true

[[acceptance]]
text = "the directories of RELEASE_7/conformance/quartzite, Q25818_* left out, stand under conformance/quartzite, _pending/Q34123_error_dropped_on_return is deleted, and the stanza lint passes"
bound = true
+++

Text and cases only. The examples write orelse on an error until R7-3. The 16 cases of Q20324 have no emitter yet: list them in PENDING of qz/tests/spelling_cases.rs. Red test: none, the gates.

Standalone: Release 7 of the designer: orelse for an absence, catch for an error
