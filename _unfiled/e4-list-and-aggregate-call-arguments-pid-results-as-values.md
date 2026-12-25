+++
id = "01M9YFKZ1JKH30Z9RJ28HZAMAE"
title = "E4: list and aggregate call arguments, pid results as values"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 5
parent = "01MANYAN56EFV8QGQ215E0W2W3"
reporter = "logandapp"
created = "2026-12-16T03:51:27Z"
updated = "2026-12-25T06:40:58Z"
scope = ["crates/quartzite/quartzite-mid/**", "crates/quartzite/qz/tests/**", "changelog.d/**", "docs/spec/DECISIONS.md"]

[[acceptance]]
text = "FnBind carries a per-declared-parameter shape (scalar, list, aggregate with field names) derived from the flattened IR names"
bound = true

[[acceptance]]
text = "a list argument is lowered element by element, each at the scale of its element, and a pid result bound by let is a usable Bound value converted exactly to the parameter scale"
bound = true

[[acceptance]]
text = "an aggregate parameter takes a nested call result or a bound call result field by field through field_argument"
bound = true

[[acceptance]]
text = "a list of the wrong length, a scalar for a list, a non-call for an aggregate, a unit mismatch are refused by name"
bound = true

[[acceptance]]
text = "FnBind.shapes and ParamShape reach lowering through IC-QZ (additive bump, freeze test, DECISIONS row) and the qz build stop point is recorded"
bound = true
+++
