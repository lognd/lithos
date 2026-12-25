+++
id = "01MAP4ZDFSX22NJS1ZPHCW3XWM"
title = "The two tests of hello_blink run on the simulated board and print passed or failed"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:14Z"
updated = "2026-12-25T08:27:14Z"
idempotency_key = "plan-1-0-V-005"
aliases = ["plan V-005"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/runner.rs", "crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/Cargo.toml", "crates/quartzite/qz/tests/test_runner.rs", "examples/hello_blink/blink/tests/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z2WFY3JZMBQWNXJPJDBR"

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[links]]
kind = "blocked-by"
target = "01MAP4Z5NVWT5F8XED423ZM5S4"

[[links]]
kind = "blocked-by"
target = "01MAP4Z71CSQHK1WAXQ5R210BG"

[[links]]
kind = "blocked-by"
target = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZAQJ47BSJFE5G8AR4MAA"

[[links]]
kind = "blocked-by"
target = "01MAP4ZB0GBTCEX1P0ES62HJEF"

[[links]]
kind = "blocked-by"
target = "01MAP4ZBTYQBPFTVHXGXY0VVC8"

[[acceptance]]
text = "In a copy of examples/hello_blink `qz test` prints `executed 2 (passed 2, failed 0)` and ends with exit 0. With `every 400ms` in the program blink_period fails with exit 1, and the message has the count 6, the band 4..=5 and the time of the last edge."
bound = false
+++

Part of: `qz test` executes the tests of the first six programs.

Rules: 28.1; 28.3; lithos 11.2.

Red test: qz::test_runner::blink_toggles_runs_and_passes.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

execute() in qz/src/runner.rs is the seam and gets only a TestRow; it needs image, netlist and facts too. qz/tests/hello_blink_run.rs fires the vectors by hand and shows what the program expects of its board.
