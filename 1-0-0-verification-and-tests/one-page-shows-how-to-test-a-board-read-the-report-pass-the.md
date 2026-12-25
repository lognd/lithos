+++
id = "01MAP55YY33Q9K9P2X2WVX4WFG"
title = "One page shows how to test a board, read the report, pass the bench and make a release"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:49Z"
updated = "2026-12-25T08:30:49Z"
idempotency_key = "plan-1-0-V-136"
aliases = ["plan V-136"]
labels = ["1.0", "area-v", "creates:docs/testing_and_release.md", "creates:crates/quartzite/qz/tests/doc_commands.rs"]
scope = ["docs/README.md", "docs/using_qz.md", ".github/workflows/ci.yml", "docs/testing_and_release.md", "crates/quartzite/qz/tests/doc_commands.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51BEY3CAHPDWXNEV7XG5F"

[[links]]
kind = "blocked-by"
target = "01MAP51FGAARK5MNPM8AN4XCQ7"

[[links]]
kind = "blocked-by"
target = "01MAP51FSDNPG7BJ7T8A0W82QE"

[[acceptance]]
text = "`docs/testing_and_release.md` leads through hello_blink from the first test to the release folder, and a script runs each command of the page in CI and compares the output. A reader who never saw the language says what each section of the report means."
bound = false
+++

Part of: The text says what 1.0 does and nothing else.

Rules: 27; 28.

Red test: qz::doc_commands::the_page_about_tests_runs_as_printed.

The bench part cannot run in CI: there the page shows a stored record, and the script checks that the shown text is that record.
