+++
id = "01M9TV6538XMNF8VJ301BG25JR"
title = "CI: macOS built by hand not gated, run on experimental, land onto experimental"
type = "task"
category = "done"
outcome = "done"
priority = "medium"
points = 3
parent = "01MANYAPEKS2B92BHXZ2KESZ3P"
reporter = "logandapp"
created = "2026-12-14T17:56:40Z"
updated = "2026-12-25T06:38:43Z"
scope = [".github/workflows/**", "docs/spec/**", "docs/build.md", "frob.toml", "grimble.toml"]

[[acceptance]]
text = "ci.yml runs on pushes to main and experimental"
bound = true

[[acceptance]]
text = "frob land targets experimental"
bound = true

[[acceptance]]
text = "No push or schedule runs macOS; a manual workflow builds and uploads macOS binaries; the spec says supported, not a gate"
bound = true
+++
