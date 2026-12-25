+++
id = "01MAP552TV5ND7C3DGECV3J185"
title = "The command knows the verbs of 1.0 and no other"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:20Z"
updated = "2026-12-25T08:30:20Z"
idempotency_key = "plan-1-0-D-019"
aliases = ["plan D-019"]
labels = ["1.0", "area-d"]
scope = ["crates/lithos/lithos-cli/src/args.rs", "crates/lithos/lithos-cli/tests/cli_args.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZXMDWXPYRHSXB38MJPS6"

[[links]]
kind = "blocked-by"
target = "01MAP513GF35VCEJ6T49K0J4EQ"

[[links]]
kind = "blocked-by"
target = "01MAP515724JCTNGFW69XSQX5W"

[[links]]
kind = "blocked-by"
target = "01MAP54VECCS3G96ADTTCZT02Z"

[[links]]
kind = "blocked-by"
target = "01MAP54XMQJ6DPC7MCGXE9339S"

[[links]]
kind = "blocked-by"
target = "01MAP54Z9RV7AJ3CQ773M7SPXK"

[[links]]
kind = "blocked-by"
target = "01MAP54ZK64RCGQMJXWZ478ZX3"

[[acceptance]]
text = "`lithos help` has new, check, build, test, flash, console, fmt, explain, show, release and lsp. `lithos derive` is M00104 with the nearest verb, and no verb ends in `not built`."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1.

Red test: lithos-cli::cli_args::no_verb_is_not_built.

The table VERBS of args.rs has about 30 verbs, each ends as not built with exit 3.
