+++
id = "01M9TMPNQEJRP733V7PMYGYDDN"
title = "Clean up reader-facing docs and stop tracking internal process files"
type = "chore"
category = "todo"
priority = "medium"
points = 3
reporter = "logandapp"
created = "2026-12-14T16:03:21Z"
updated = "2026-12-14T16:03:21Z"
scope = ["README.md", "docs/**", "tools/**", "design/**", "grimble.toml", "grimble.lock", ".gitignore", "COMMS/**", "changelog.d/**", "crates/quartzite/qz/**"]

[[acceptance]]
text = "Reader-facing docs match what qz check and qz build do on examples/blinky and every relative link resolves"
bound = false

[[acceptance]]
text = "Internal process files are untracked, stay on disk, and no tracked config refers to them"
bound = false
+++
