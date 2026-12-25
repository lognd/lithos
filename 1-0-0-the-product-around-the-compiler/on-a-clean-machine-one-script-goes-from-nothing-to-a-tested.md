+++
id = "01MAP556GQ378BSKKP3HYMPMA7"
title = "On a clean machine one script goes from nothing to a tested image in under a minute"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:24Z"
updated = "2026-12-25T08:30:24Z"
idempotency_key = "plan-1-0-D-077"
aliases = ["plan D-077"]
labels = ["1.0", "area-d", "creates:tools/first_minutes.py", "creates:tools/tests/test_first_minutes.py"]
scope = [".github/workflows/nightly.yml", "tools/first_minutes.py", "tools/tests/test_first_minutes.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVDKXK8EXEJPFKKPH6TP"

[[links]]
kind = "blocked-by"
target = "01MAP54DG5N0JVYHYZGQ9C7890"

[[links]]
kind = "blocked-by"
target = "01MAP551832ZHTYEB1NFK94DHE"

[[links]]
kind = "blocked-by"
target = "01MAP55345YT35HT5T9N4DNZWD"

[[acceptance]]
text = "On fresh runners of the three systems the script installs, makes a project for each of the three boards, checks, builds, tests and copies the image into a folder that stands in for the board. It prints the time of each step and fails above 60 s."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 14.6.

Red test: tools/tests/test_first_minutes.py::test_from_nothing_to_a_tested_image.

Rulings: D-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

The script half of X10. The rest of the five minutes is reading, plugging in and typing.
