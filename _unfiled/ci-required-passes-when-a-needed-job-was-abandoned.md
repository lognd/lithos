+++
id = "01M9TR7GW5KDY498EHMN55Z3E3"
title = "ci required passes when a needed job was abandoned"
type = "bug"
category = "done"
outcome = "done"
priority = "high"
reporter = "logandapp"
created = "2026-12-14T17:04:59Z"
updated = "2026-12-14T17:10:16Z"
scope = [".github/workflows/ci.yml"]

[[acceptance]]
text = "the aggregator script fails on any needed result other than success"
bound = true
+++

Run 49339672941 attempt 1: rust (macos-latest) got no runner, needs results read success success success abandoned success, and ci required passed. Pass only when every needed result is exactly success.
