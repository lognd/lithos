+++
id = "01MAP4ZM7PR457KM0WY78E9SXJ"
title = "Each rule that could not decide names the one fact that would decide it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:21Z"
updated = "2026-12-25T08:27:21Z"
idempotency_key = "plan-1-0-U-112"
aliases = ["plan U-112"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cup/src/erc_report.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-board/src/erc.rs", "docs/using_cup.md", "docs/spec/cuprite/README.md", "examples/*/README.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFZSMD1WVG6XHETGS0TC"

[[acceptance]]
text = "`cup check` prints one line for each open row: rule, place, missing fact and the file to write it in, then `open: <n>`, exit 0; `--format json` gives one object for each; the lines `not checked`, `unproved` and `unchecked claims` are gone; what 1.0 never checks is one fixed sentence; the README of cuprite says what exit 0 means."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.5 Reporting; 7.3 not checked.

Red test: cup::cli::an_open_row_names_the_fact_and_the_file.

Rulings: U-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Every board prints 14 names of rules that no build runs in full (ERC_NOT_RUN in check.rs): what 1.0 leaves out stands in the sentence of limits, not in each run. Defect 23: the README says that compiling proves every obligation.
