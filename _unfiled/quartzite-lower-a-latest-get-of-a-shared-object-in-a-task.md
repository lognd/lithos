+++
id = "01M9XXDFY4JTJS8VFMKSRF239D"
title = "quartzite: lower a Latest get of a shared object in a task body (ESC-4c)"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAKP35ZY61G7X02Q6VHQ5"
reporter = "logandapp"
created = "2026-12-15T22:33:21Z"
updated = "2026-12-25T06:40:27Z"
labels = ["creates:changelog.d/01M9XXDFY4JTJS8VFMKSRF239D.added.md"]
scope = ["crates/quartzite/**", "docs/spec/DECISIONS.md", "docs/spec/quartzite/**", "conformance/quartzite/**", "examples/bldc_esc/**", "changelog.d/01M9XXDFY4JTJS8VFMKSRF239D.added.md"]

[[acceptance]]
text = "a Latest parameter is bound to its shared object and r.get() orelse return lowers to one plain load of the object"
bound = true

[[acceptance]]
text = "a shared object wider than a plain load or a Latest bound to no shared object is refused by name"
bound = true

[[acceptance]]
text = "bldc_esc qz build stop moves past r and is still an honest named refusal"
bound = true
+++
