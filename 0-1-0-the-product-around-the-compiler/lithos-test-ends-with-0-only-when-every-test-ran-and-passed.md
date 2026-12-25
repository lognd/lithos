+++
id = "01MAP4ZT21K1RAGAG6QW0A2SJC"
title = "`lithos test` ends with 0 only when every test ran and passed"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:27Z"
updated = "2026-12-25T08:27:27Z"
idempotency_key = "plan-1-0-D-014"
aliases = ["plan D-014"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/tests/test_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/**", "crates/lithos/lithos-cli/tests/test_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZRYS13PDJG9XH5T8F52R"

[[acceptance]]
text = "`lithos test` checks, builds and hands names, `--json` and `--bench` to `qz test`. A failed test gives exit 1, a test that was not executed exit 3 with its name, a project without a test exit 0 and the words `no tests`."
bound = false
+++

Part of: One command checks, builds and tests a board with its firmware and ends with one answer.

Rules: lithos 10.1, 11.8.

Red test: lithos-cli::test_verb::a_test_that_did_not_run_is_no_pass.

Every test of qz ends as not executed today (runner.rs::execute returns None), so this can be tested at once. `--bench` asks a person: keep the terminal connected to qz. Area V waits for this verb with its bring-up.
