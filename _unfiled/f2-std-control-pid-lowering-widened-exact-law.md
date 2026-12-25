+++
id = "01M9Y8S0491A7N5HGTNA1J3Q5W"
title = "F2: std.control.pid lowering (widened exact law)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T01:51:52Z"
updated = "2026-12-25T06:40:47Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/04_regolith/4_12_std_control.md"]

[[acceptance]]
text = "a std.control.pid call lowers inline to the exact law of lithos 4.12, equal to the exact-rational oracle on boundary vectors"
bound = true

[[acceptance]]
text = "a value that does not fit one 32-bit word is refused by name before any code is emitted"
bound = true

[[acceptance]]
text = "nonzero kd, a non-identity filter, an r: argument and a call outside a run period are refused by name"
bound = true

[[acceptance]]
text = "the run period reaches lowering through BodyInput (IC-QZ bump)"
bound = true
+++
