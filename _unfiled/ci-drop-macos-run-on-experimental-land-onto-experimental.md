+++
id = "01M9TV6538XMNF8VJ301BG25JR"
title = "CI: drop macOS, run on experimental, land onto experimental"
type = "task"
category = "in-progress"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-14T17:56:40Z"
updated = "2026-12-14T17:56:43Z"
scope = [".github/workflows/**", "docs/spec/**", "docs/build.md", "frob.toml", "grimble.toml"]

[[acceptance]]
text = "No workflow runs a macOS job and the spec says macOS is not currently gated"
bound = false

[[acceptance]]
text = "ci.yml runs on pushes to main and experimental"
bound = false

[[acceptance]]
text = "frob land targets experimental"
bound = false
+++
