+++
id = "01MAP55345YT35HT5T9N4DNZWD"
title = "One line in a shell installs, updates and removes lithos on Linux and macOS"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:20Z"
updated = "2026-12-25T08:30:20Z"
idempotency_key = "plan-1-0-D-074"
aliases = ["plan D-074"]
labels = ["1.0", "area-d", "creates:tools/install.sh", "creates:tools/tests/test_install.py"]
scope = [".github/workflows/ci.yml", "tools/install.sh", "tools/tests/test_install.py"]

[[links]]
kind = "blocked-by"
target = "01MAP54VQN09Q4S3G08QX1N4HA"

[[acceptance]]
text = "The line fetches the archive, compares its checksum, puts the programs into ~/.lithos/bin, enters the path for sh, bash, zsh and fish and prints the next command. A second run updates, `--uninstall` leaves nothing, a wrong checksum changes nothing. No root."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 10.2 Distribution.

Red test: tools/tests/test_install.py::test_a_wrong_checksum_changes_nothing.

Rulings: D-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

A file that curl fetched has no quarantine mark on macOS, one from a browser has: the page has to say what to do then. Test with a local server in place of the release page.
