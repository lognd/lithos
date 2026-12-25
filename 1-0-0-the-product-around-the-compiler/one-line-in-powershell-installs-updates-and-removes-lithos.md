+++
id = "01MAP551832ZHTYEB1NFK94DHE"
title = "One line in PowerShell installs, updates and removes lithos on Windows"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:18Z"
updated = "2026-12-25T08:30:18Z"
idempotency_key = "plan-1-0-D-075"
aliases = ["plan D-075"]
labels = ["1.0", "area-d", "creates:tools/install.ps1", "creates:tools/tests/test_install.py"]
scope = [".github/workflows/ci.yml", "tools/install.ps1", "tools/tests/test_install.py"]

[[links]]
kind = "blocked-by"
target = "01MAP54VQN09Q4S3G08QX1N4HA"

[[acceptance]]
text = "It does the same for the user without administrator rights under %LOCALAPPDATA% and in the user's Path, on Windows 10 and 11 and on Windows for ARM, where the x86_64 programs run. `lithos --version` answers in a new terminal. CI runs it on a clean runner."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 10.2 Distribution.

Red test: tools/tests/test_install.py::test_windows_path_is_entered_once.

Rulings: D-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

A PC with Smart App Control blocks a program without a signature and has no exception for a single one (support page of Microsoft): D-Q8 asks the owner for a certificate.
