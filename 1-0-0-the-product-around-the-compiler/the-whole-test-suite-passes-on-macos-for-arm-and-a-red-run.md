+++
id = "01MAP55VCTXPAMH93W29KC5QG3"
title = "The whole test suite passes on macOS for ARM, and a red run there stops a release"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:45Z"
updated = "2026-12-25T08:30:45Z"
idempotency_key = "plan-1-0-D-264"
aliases = ["plan D-264"]
labels = ["1.0", "area-d", "creates:.github/workflows/release.yml"]
scope = [".github/workflows/macos.yml", ".github/workflows/release.yml"]

[[links]]
kind = "blocked-by"
target = "01MAP54VQN09Q4S3G08QX1N4HA"

[[acceptance]]
text = "The job runs every night and at a tag, not for each change. The release job asks for a green one of the same commit."
bound = false
+++

Part of: Each promise that a machine can check is checked on every change or every night.

Rules: lithos 14.6.5.

Red test: .github/workflows/macos.yml.

The workflow exists and is started by hand. Hosted Mac runners are slow to come: never in the path of a merge.
