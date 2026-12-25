+++
id = "01MAP55XYQGG2AJV2X7891FZ7R"
title = "The page `Using cup` shows every verb, line and exit code as they are"
type = "docs"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:48Z"
updated = "2026-12-25T08:30:48Z"
idempotency_key = "plan-1-0-U-251"
aliases = ["plan U-251"]
labels = ["1.0", "area-u"]
scope = ["docs/using_cup.md", "crates/cuprite/cup/tests/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP504BTAW941VE10PQ7A3QV"

[[links]]
kind = "blocked-by"
target = "01MAP5526M2W7F3T8J11ZYRS9H"

[[links]]
kind = "blocked-by"
target = "01MAP55GTBDWYW2T33S88NBG0N"

[[acceptance]]
text = "docs/using_cup.md shows check, export and import with one transcript each, which a test compares with the output of the tool; what 1.0 does not check on a board stands in one list of at most ten lines; every flag of the page exists and every flag of the tool is on the page."
bound = false
+++

Part of: The documents of cuprite say what 1.0 does and nothing else.

Rules: docs.

Red test: cup::cli::the_transcripts_of_using_cup_are_what_cup_prints.

The page says today that there is no `--version` and no `--format`; both exist since ~DMYJ7PY. A page that no test reads goes stale.
