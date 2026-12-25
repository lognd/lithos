+++
id = "01M9ZJ2A8SQSJAA24QN6WAVYZ1"
title = "quartzite: shared write form of a task body and the ceiling report (21.1)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-16T13:53:29Z"
updated = "2026-12-25T06:41:13Z"
scope = ["crates/quartzite/**", "conformance/quartzite/**", "docs/spec/**", "changelog.d/**", "conformance/lithos/*shared_*/**"]

[[acceptance]]
text = "A shared T task parameter bound by run to a shared object of the same scalar type; n.write(expr) lowers to one volatile store of the object width (21.1 elision, one core)"
bound = true

[[acceptance]]
text = "A touch of a shared parameter other than .write(..) is Q34101 shared_access_outside_lock at the first character, message names the parameter and the object"
bound = true

[[acceptance]]
text = "The report line of a shared object names its writers and its ceiling; lock, read(), two-writer masked regions stay refused by name"
bound = true
+++
