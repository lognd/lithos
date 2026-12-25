+++
id = "01MAP55C6TVXDGC60A5PS31DCT"
title = "Each line of the release list is proved by a job or by a record that a person signed"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:30Z"
updated = "2026-12-25T08:30:30Z"
idempotency_key = "plan-1-0-D-286"
aliases = ["plan D-286"]
labels = ["1.0", "area-d", "creates:docs/release_list.md", "creates:tools/release_check.py", "creates:tools/tests/test_release_check.py", "creates:CHANGELOG.md"]
scope = ["changelog.d/**", "docs/release_list.md", "tools/release_check.py", "tools/tests/test_release_check.py", "CHANGELOG.md"]

[[links]]
kind = "blocked-by"
target = "01MAP54VQN09Q4S3G08QX1N4HA"

[[links]]
kind = "blocked-by"
target = "01MAP556GQ378BSKKP3HYMPMA7"

[[acceptance]]
text = "docs/release_list.md has a line for each of X1 to X10, for the import into KiCad, for every bench record and for the first minutes, with the job or file that proves it. A script refuses the tag while one is missing or older than what it proves. The changelog of 1.0 comes from changelog.d."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: lithos 14.6.3.

Red test: tools/tests/test_release_check.py::test_a_stale_record_refuses_the_tag.

Area U puts its check with three versions of KiCad here, area V its bench records.
