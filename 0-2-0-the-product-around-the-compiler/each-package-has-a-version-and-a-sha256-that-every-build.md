+++
id = "01MAP51BQZ239E87AVJ0JPD50F"
title = "Each package has a version and a sha256 that every build states"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:18Z"
updated = "2026-12-25T08:28:18Z"
idempotency_key = "plan-1-0-D-023"
aliases = ["plan D-023"]
labels = ["1.0", "area-d"]
scope = ["crates/lithos/magnetite/**", "crates/quartzite/qz/src/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z1NM4RZGG1T17A81VB30"

[[acceptance]]
text = "`qz check --json` of blinky lists each package with name, version, sha256 and its origin, project or program. One changed byte in a part file changes that sum and no other, and the sums are equal on two hosts."
bound = false
+++

Part of: Every package lies once in the repository and travels inside the program.

Rules: lithos 10.2.

Red test: magnetite::packages::one_byte_changes_one_sum.

For the list of sources in the release folder of area V. Sum over the sorted pairs of path and bytes with `/` as separator; regolith-hash has sha256. In place of the lock file (D-Q11).
