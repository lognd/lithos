+++
id = "01MAP55A3W5CSM4TEE4Y33BFMG"
title = "What 1.0 promises to keep stands in one file, and a change of it asks for a version"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:27Z"
updated = "2026-12-25T08:30:27Z"
idempotency_key = "plan-1-0-D-282"
aliases = ["plan D-282"]
labels = ["1.0", "area-d", "creates:docs/surface_1_0.txt", "creates:tools/surface.py", "creates:tools/tests/test_surface.py"]
scope = [".github/workflows/ci.yml", "docs/surface_1_0.txt", "tools/surface.py", "tools/tests/test_surface.py"]

[[links]]
kind = "blocked-by"
target = "01MAP552TV5ND7C3DGECV3J185"

[[links]]
kind = "blocked-by"
target = "01MAP553DHCQD36DG2ZDYQ7RVM"

[[links]]
kind = "blocked-by"
target = "01MAP5541QSHVP3BGNHP1TVH2H"

[[links]]
kind = "blocked-by"
target = "01MAP554C2SEAXENN0P0F7ZP8M"

[[links]]
kind = "blocked-by"
target = "01MAP554NETDVSNVZ0795FASC6"

[[links]]
kind = "blocked-by"
target = "01MAP554ZD1PEW8ZE6XPP6F2T8"

[[acceptance]]
text = "A script makes docs/surface_1_0.txt: codes with slugs, words, the sum of the grammar page, keys of lithos.toml, verbs with options, exit codes, the fields of every JSON output and of the netlist, the headers of std. In CI a new line asks for 1.(n+1), a changed or missing one is refused."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: 1.0/00_scope.md X9.

Red test: tools/tests/test_surface.py::test_a_renamed_field_is_refused.

The report for people is not in the file, only its JSON. The text of a message may change, its code and slug not.
