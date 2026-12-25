+++
id = "01MAP54VQN09Q4S3G08QX1N4HA"
title = "A tag builds the three archives with their checksums and opens a draft of the release"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:13Z"
updated = "2026-12-25T08:30:13Z"
idempotency_key = "plan-1-0-D-073"
aliases = ["plan D-073"]
labels = ["1.0", "area-d", "creates:.github/workflows/release.yml", "creates:tools/make_archive.py", "creates:tools/tests/test_archive.py"]
scope = [".github/workflows/release.yml", "tools/make_archive.py", "tools/tests/test_archive.py"]

[[links]]
kind = "blocked-by"
target = "01MAP54RD8RDX0NMC5RZ60DK2H"

[[acceptance]]
text = "A trial tag gives archives for Linux x86_64, Windows x86_64 and macOS arm64 and SHA256SUMS as a draft that a person publishes. The job stops when the tag is not the version in Cargo.toml or when CI of that commit is not green."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 14.6.3.

Red test: tools/tests/test_archive.py::test_a_tag_that_is_not_the_version_is_refused.

CI keeps the programs of main for 7 days today and has no release job. The owner's project frob has a release.yml of this kind.
