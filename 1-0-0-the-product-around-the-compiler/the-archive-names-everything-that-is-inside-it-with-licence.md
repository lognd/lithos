+++
id = "01MAP55SA4WASTE9XDK8WS05CJ"
title = "The archive names everything that is inside it, with licence texts"
type = "chore"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:43Z"
updated = "2026-12-25T08:30:43Z"
idempotency_key = "plan-1-0-D-076"
aliases = ["plan D-076"]
labels = ["1.0", "area-d", "creates:tools/licences.py", "creates:LICENSE-MIT-0", "creates:packages/**", "creates:tools/tests/test_archive.py"]
scope = ["deny.toml", "tools/licences.py", "LICENSE-MIT-0", "packages/**", "tools/tests/test_archive.py"]

[[links]]
kind = "blocked-by"
target = "01MAP54Q39P8WD39CJ0B1VRG9G"

[[acceptance]]
text = "LICENSES.txt lists each crate that is linked, for each system, with version, licence and text, and the licences of std, part files and extension. A crate without a text stops the release. The repository has the file LICENSE-MIT-0, and each file of packages/ says its licence in its first line."
bound = false
+++

Part of: lithos is on a computer with one line, on Linux, macOS and Windows.

Rules: lithos 14.7.

Red test: tools/tests/test_archive.py::test_every_linked_crate_has_a_licence_text.

14.7 names LICENSE-MIT-0 for std and for code that lands in an image; the file does not exist. deny.toml lists the allowed licences already.
