+++
id = "01MAP554NETDVSNVZ0795FASC6"
title = "One page has every verb with its options, its output and its exit codes"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:22Z"
updated = "2026-12-25T08:30:22Z"
idempotency_key = "plan-1-0-D-223"
aliases = ["plan D-223"]
labels = ["1.0", "area-d", "creates:docs/commands.md"]
scope = ["docs/using_lithos.md", "docs/using_qz.md", "docs/README.md", "docs/commands.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[links]]
kind = "blocked-by"
target = "01MAP552TV5ND7C3DGECV3J185"

[[acceptance]]
text = "docs/commands.md takes the place of using_lithos.md and using_qz.md. A test compares verbs and options with `lithos help`, and the page runner types each example. The JSON output of each verb is described field by field."
bound = false
+++

Part of: Whoever knows C, embedded Rust or an existing board finds a page that starts there.

Rules: lithos 10.1.

Red test: tools/tests/test_run_page.py::test_the_page_of_commands.

using_lithos.md says today that lithos prints nothing, which is no longer so.
