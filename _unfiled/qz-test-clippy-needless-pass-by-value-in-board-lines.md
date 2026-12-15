+++
id = "01M9VJ1HAXN0MCEQ6SR4REA8CZ"
title = "qz test: clippy needless_pass_by_value in board_lines"
type = "bug"
category = "in-progress"
priority = "medium"
reporter = "logandapp"
created = "2026-12-15T00:36:06Z"
updated = "2026-12-15T00:37:36Z"
scope = ["crates/quartzite/qz/tests/examples.rs"]

[[acceptance]]
text = "given the workspace, when clippy runs with -D warnings, then it is clean"
bound = false
+++

clippy -D warnings fails on the helper added by ~3D0V2EG.
