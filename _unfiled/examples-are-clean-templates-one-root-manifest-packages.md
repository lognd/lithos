+++
id = "01M9TXPWE9PSJ9SSXR06QHN50Y"
title = "Examples are clean templates: one root manifest, packages under pkgs/, tests per member, a README per example"
type = "story"
category = "done"
outcome = "done"
priority = "medium"
points = 5
reporter = "logandapp"
created = "2026-12-14T18:40:45Z"
updated = "2026-12-14T18:54:25Z"
scope = ["examples/**", "crates/**/tests/**", "changelog.d/**", "conformance/lithos/slice_bldc/**", "docs/spec/**"]

[[acceptance]]
text = "each example has one root lithos.toml plus one per package under pkgs/"
bound = true

[[acceptance]]
text = "each example README states only claims that qz verifies"
bound = true
+++
