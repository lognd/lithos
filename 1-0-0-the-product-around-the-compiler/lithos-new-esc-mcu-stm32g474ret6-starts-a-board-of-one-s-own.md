+++
id = "01MAP5566ZHQEDX4KDGSMEND09"
title = "`lithos new esc --mcu stm32g474ret6` starts a board of one's own from its processor"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:23Z"
updated = "2026-12-25T08:30:23Z"
idempotency_key = "plan-1-0-D-033"
aliases = ["plan D-033"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/new.rs", "creates:crates/lithos/lithos-cli/tests/new_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/new.rs", "crates/lithos/lithos-cli/tests/new_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTW2YF6S6AHAR1KJZYVY"

[[links]]
kind = "blocked-by"
target = "01MAP553QBYC2MZJK7FF6Z4HQW"

[[acceptance]]
text = "The new board file has every supply, ground, reset and boot pin of the processor on a net, its capacitors, one LED and the debug header. `cup check` takes it and prints one open row for each number that only the designer knows. The six line program builds on it."
bound = false
+++

Part of: `lithos new` makes a project that checks, builds and passes its test at once.

Rules: lithos 1.7, 10.1.

Red test: lithos-cli::new_verb::a_board_of_ones_own_starts_from_its_processor.

Rulings: D-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

The first step of the engineer with an own board. blink_board.cup of examples/hello_blink is the pattern.
