+++
id = "01MAP54RD8RDX0NMC5RZ60DK2H"
title = "The Linux programs run on Debian 11, Ubuntu 20.04 and Alpine"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:09Z"
updated = "2026-12-25T08:30:09Z"
idempotency_key = "plan-1-0-D-072"
aliases = ["plan D-072"]
labels = ["1.0", "area-d", "creates:tools/make_archive.py", "creates:tools/tests/test_archive.py"]
scope = [".github/workflows/ci.yml", "tools/make_archive.py", "tools/tests/test_archive.py"]

[[links]]
kind = "blocked-by"
target = "01MAP54Q39P8WD39CJ0B1VRG9G"

[[acceptance]]
text = "In containers of the three the archive makes a project and tests it with exit 0. A test fails when one of the three programs asks for a dynamic library."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 14.6.

Red test: tools/tests/test_archive.py::test_the_linux_programs_need_no_library.

Target x86_64-unknown-linux-musl. Its memory allocator is slow with many small pieces: time the check of bldc_esc before and after.
