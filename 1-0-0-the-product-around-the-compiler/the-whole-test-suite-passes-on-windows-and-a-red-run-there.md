+++
id = "01MAP55V3A6596WFXHY6MG3D16"
title = "The whole test suite passes on Windows, and a red run there stops a merge"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:45Z"
updated = "2026-12-25T08:30:45Z"
idempotency_key = "plan-1-0-D-263"
aliases = ["plan D-263"]
labels = ["1.0", "area-d"]
scope = [".github/workflows/ci.yml", "crates/**", "tools/**"]

[[acceptance]]
text = "The job `windows` of ci.yml loses its word informational and its permission to fail. It runs the same tests as Linux but for a list of exceptions with a reason each, which is empty at the freeze."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: lithos 14.6.5.

Red test: .github/workflows/ci.yml (job windows).

The owner works on Windows for ARM, and preland.sh has a block for it. Known traps: line ends, `\` in paths, open files that cannot be replaced.
