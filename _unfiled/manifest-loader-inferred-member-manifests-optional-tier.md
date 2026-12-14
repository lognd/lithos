+++
id = "01M9TWHXGWX77ZV5X5R2ANPEW1"
title = "Manifest loader: inferred member manifests, optional tier version, no globs, sole '.' member"
type = "story"
category = "in-progress"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-14T18:20:34Z"
updated = "2026-12-14T18:20:38Z"
scope = ["crates/lithos/magnetite/**", "crates/quartzite/qz/**", "docs/spec/**", "conformance/lithos/**", "changelog.d/**"]

[[acceptance]]
text = "member manifests optional and inferred from directory and source extensions"
bound = false

[[acceptance]]
text = "[<product>] version optional; wrong tier is M00113"
bound = false

[[acceptance]]
text = "glob in members is M00125, '.' accepted only as sole member"
bound = false
+++
