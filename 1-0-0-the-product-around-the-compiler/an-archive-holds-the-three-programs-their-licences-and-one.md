+++
id = "01MAP54Q39P8WD39CJ0B1VRG9G"
title = "An archive holds the three programs, their licences and one page, and runs from any directory"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:08Z"
updated = "2026-12-25T08:30:08Z"
idempotency_key = "plan-1-0-D-071"
aliases = ["plan D-071"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/install_tree.rs", "creates:tools/make_archive.py"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/install_tree.rs", "tools/make_archive.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z04N2TPWFFH7NHW6D33C"

[[acceptance]]
text = "The archive unpacks to lithos, qz, cup, LICENSES.txt and README.txt. `lithos --version` prints release, commit and the sha256 of the three programs. It runs from a directory with blanks and with letters outside ASCII in its path; without qz beside it the message names the missing file."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 10.2 Distribution.

Red test: lithos-cli::install_tree::the_programs_run_from_a_directory_with_blanks.

All packages are inside the programs (~HW6D33C (D-021)), so nothing else has to be found. `.tar.gz` for Linux and macOS, `.zip` for Windows: `.tar.zst`, which 10.2 names, does not open everywhere.
