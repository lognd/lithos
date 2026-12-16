+++
id = "01M9Y3P45ZSWNB12WZMEE2DJXD"
title = "cuprite: kicad_pcb layout comparison (C53603 x4 cases)"
type = "task"
category = "todo"
priority = "medium"
points = 8
reporter = "logandapp"
created = "2026-12-16T00:22:55Z"
updated = "2026-12-16T00:22:55Z"
scope = ["crates/cuprite/**", "conformance/cuprite/**", "docs/spec/**", "docs/notes/**", "changelog.d/**"]

[[acceptance]]
text = "A .kicad_pcb reader at the three covered file versions yields footprints with reference, path uuid, lithos.path, attributes, pads and nets"
bound = false

[[acceptance]]
text = "C53603 base case refuses a pad net swap naming the net and both pad sets and accepts the matching layout"
bound = false

[[acceptance]]
text = "C53603 reference, duplicate and not_fitted cases refuse their seeded layout and accept the clean one"
bound = false

[[acceptance]]
text = "A file version outside the table is C53605 layout_format_unsupported"
bound = false
+++
