+++
id = "01MAP4ZXMDWXPYRHSXB38MJPS6"
title = "`lithos`, `lithos help` and `lithos --help` list every verb in one line each and end with 0"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:31Z"
updated = "2026-12-25T08:27:31Z"
idempotency_key = "plan-1-0-D-015"
aliases = ["plan D-015"]
labels = ["1.0", "area-d"]
scope = ["crates/lithos/lithos-cli/src/args.rs", "crates/lithos/lithos-cli/tests/cli_args.rs"]

[[acceptance]]
text = "The three print the same list: the verb and what it does in at most eight words. `lithos help flash` prints its options and one example. A verb of the table without such a line fails the test."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1.

Red test: lithos-cli::cli_args::help_lists_every_verb.

Today `lithos` alone is M00104 and `--help` is an unknown flag. qz and cup have no help either: they answer that they are parts of lithos and name `lithos help`.
