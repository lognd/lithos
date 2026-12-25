+++
id = "01MAP55T6T75T26XSDA3TMX61M"
title = "The README of the repository says in one screen what lithos is, shows six lines and leads on"
type = "docs"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:44Z"
updated = "2026-12-25T08:30:44Z"
idempotency_key = "plan-1-0-D-224"
aliases = ["plan D-224"]
labels = ["1.0", "area-d"]
scope = ["README.md", "docs/README.md", "docs/build.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVYYKREW73X93J2P4NN6"

[[acceptance]]
text = "One sentence, the six line program, one refusal with its message, the line that installs, the boards and processors that 1.0 knows, and links to tutorial, commands and examples. Building from source is on its own page."
bound = false
+++

Part of: Whoever knows C, embedded Rust or an existing board finds a page that starts there.

Rules: lithos 14.7.

Red test: tools/tests/test_run_page.py::test_the_readme_of_the_repository.
