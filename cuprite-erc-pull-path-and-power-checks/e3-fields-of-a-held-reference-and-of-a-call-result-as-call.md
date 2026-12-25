+++
id = "01M9YB7NWBH2DX8C3DC55ZFQ0T"
title = "E3: fields of a held reference and of a call result as call arguments"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-16T02:34:50Z"
updated = "2026-12-25T06:40:51Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "changelog.d/**", "docs/spec/DECISIONS.md", "docs/spec/lithos/04_regolith/4_12_std_control.md"]

[[acceptance]]
text = "a field of a held Latest reference (rf.id) is cut from the one held word at its layout offset, sign-extended, and passed at the parameter scale; equal to the exact value on every field value"
bound = true

[[acceptance]]
text = "a field of a call result (i.d) is loaded from the result block of its call at its stored index and passed at the parameter scale"
bound = true

[[acceptance]]
text = "a field of another unit is refused by name, of another scale is converted exactly (ties to even, saturated at the range) or refused by name, and a missing or non-number field is refused by name"
bound = true

[[acceptance]]
text = "the field layout of a Latest bind and of a fn result reach lowering through IC-QZ (additive bump, freeze test, DECISIONS row)"
bound = true
+++
