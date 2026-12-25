+++
id = "01MAP55ZHV16Q8ZBP8N6Y1FGR2"
title = "The first program has six lines, the same wherever a reader meets it"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:49Z"
updated = "2026-12-25T08:46:17Z"
idempotency_key = "plan-1-0-D-034"
aliases = ["plan D-034"]
labels = ["1.0", "area-d", "creates:packages/boards/**", "creates:docs/tutorial/**"]
scope = ["examples/blinky/**", "README.md", "packages/boards/**", "docs/tutorial/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTW2YF6S6AHAR1KJZYVY"

[[links]]
kind = "blocked-by"
target = "01MAP53G8Y08R9983E7X5BKC0D"

[[links]]
kind = "blocked-by"
target = "01MAP55FKDR9W0SEBXG6QKAABZ"

[[links]]
kind = "blocked-by"
target = "01MAP55T6T75T26XSDA3TMX61M"

[[links]]
kind = "blocked-by"
target = "01MAP5WNH75DCEDX7BBASS9BPW"

[[acceptance]]
text = "blink.qz of `lithos new`, examples/blinky, the README and the first page of the tutorial show the same six lines: board, runtime, reset cause, task, run line, supervision. A test counts them and compares the four places."
bound = false
+++

Part of: `lithos new` makes a project that checks, builds and passes its test at once.

Rules: quartzite 0.5, 20.4, 27.5.

Red test: lithos-cli::new_verb::the_first_program_is_six_lines_everywhere.

Rulings: D-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Today a policy line with a waiver stands between them, because the board states no identity (Q07216). `runtime { ..board.runtime }` builds today, and the reset cause is asked for by Q37203.
