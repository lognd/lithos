+++
id = "01MANVH9QZG1D8FH12KDBQVA4G"
title = "R7-4 stage 2: the wrong one of the two words is Q20324, either word on a value that can be both is Q25818 (4 pending cases move or are new)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 5
parent = "01MANY4C796FGBRSSRW640FYSH"
reporter = "logandapp"
created = "2026-12-25T05:42:12Z"
updated = "2026-12-25T14:33:30Z"
idempotency_key = "designer-r7-4"
labels = ["designer-r7", "standalone", "creates:conformance/quartzite/Q25818_*/**"]
scope = ["crates/quartzite/quartzite-front/**", "crates/quartzite/qz/**", "crates/lithos/lithos-conformance/tests/corpus.rs", "conformance/quartzite/_pending/Q25818_*/**", "conformance/quartzite/Q25818_*/**", "changelog.d/01MAQ0R74DBQVA4G0000000001.changed.md"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[acceptance]]
text = "the 16 cases Q20324_* are refused at the word with the text of 15.5, and the edit of the finding turns refuse/ into accept/ in each of them"
bound = true

[[acceptance]]
text = "the 4 cases Q25818_* stand under conformance/quartzite, out of _pending, and are refused at the word; the test of corpus.rs reads them there"
bound = true

[[acceptance]]
text = "Q25815_outcome_op_on_non_outcome__after_block is refused, and respell_catch.py --check <root> stays at 0 on the examples and the corpus"
bound = true

[[acceptance]]
text = "in examples/bldc_esc the wrong word on line 28, 29 or 35 prints one finding, at the word, and exit 1"
bound = true

[[acceptance]]
text = "an operand whose type the front end does not know stops as not built and is never passed over"
bound = true
+++

Rule: rows R7-02 and R4-10. The operand is a none, an error or both: the declared type of a call (ret_syntax, outcome.rs), read() of a Sensor, get() of a Latest, pop, peek and push of a queue; a chain adds what its steps add (15.3); within d adds an error, on a call, on await and on a block. RichTy::Read and RichTy::Get already tell the first two apart, so Q20324_*__sensor_read and __latest_get can be first (notes/trial_crates.patch does only those two; with it every crate test passes that passes on main). After the finding the value goes on as with the right word: else the lines that use it print not built and hide the finding. Red tests: the cases.

Standalone: Release 7 of the designer: orelse for an absence, catch for an error
