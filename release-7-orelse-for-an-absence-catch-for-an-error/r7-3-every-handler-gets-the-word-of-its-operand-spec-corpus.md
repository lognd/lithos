+++
id = "01MANVH21QDDTK16Y4QZS1H9GF"
title = "R7-3 every handler gets the word of its operand: spec, corpus, examples and crate tests in one change, with the front end reading catch return"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
class = "expedite"
points = 3
parent = "01MANY4C796FGBRSSRW640FYSH"
reporter = "logandapp"
created = "2026-12-25T05:42:04Z"
updated = "2026-12-25T13:25:33Z"
idempotency_key = "designer-r7-3"
labels = ["designer-r7", "standalone"]
scope = ["docs/spec/**", "conformance/**", "examples/**", "crates/quartzite/quartzite-front/**", "crates/quartzite/quartzite-mid/**"]

[[links]]
kind = "blocked-by"
target = "01MANVGVCF76BE642FAR3CW9PK"

[[acceptance]]
text = "hunks_r7.py apply <root> 3 and respell_catch.py --out <root> <root> --crates ran; respell_catch.py --check <root> --crates then prints wrong words: 0, to do by hand: 0"
bound = true

[[acceptance]]
text = "respell_catch.py --columns <before> <root> prints wrong: 0; the spec gates, the grammar gate and the stanza lint pass"
bound = true

[[acceptance]]
text = "the front end reads <v> catch return where it reads <v> orelse return, and Q25802 fallible_used_as_plain advises catch return on a reading and orelse return on a get()"
bound = true

[[acceptance]]
text = "examples/bldc_esc builds to the bytes of its golden, and every crate test passes"
bound = true
+++

Rule: row R7-04. A place that came to main after f55f177 and that the script cannot decide is printed: read it and put it into BY_HAND with the reason. The records (DECISIONS.md, DEFECTS files) stay. The front end takes either word until R7-4. By hand: items/tree.rs (the words after a value), items/rich.rs (the list of forms, two messages). Red test: catch_return_is_read in tests/handles.rs.

Standalone: Release 7 of the designer: orelse for an absence, catch for an error
