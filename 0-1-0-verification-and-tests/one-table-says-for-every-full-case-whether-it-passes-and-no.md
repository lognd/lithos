+++
id = "01MAP50190B0Z6WFAN4B44KND3"
title = "One table says for every full case whether it passes, and no case may get worse"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:34Z"
updated = "2026-12-25T08:27:34Z"
idempotency_key = "plan-1-0-V-096"
aliases = ["plan V-096"]
labels = ["1.0", "area-v", "creates:conformance/score.tsv"]
scope = ["crates/lithos/lithos-conformance/src/main.rs", "crates/lithos/lithos-conformance/src/runner.rs", "crates/quartzite/qz/tests/spelling_cases.rs", "crates/quartzite/qz/tests/numeric_cases.rs", "crates/quartzite/qz/tests/fn_cases_full.rs", "crates/quartzite/qz/tests/pwm_cases.rs", ".github/workflows/ci.yml", "conformance/score.tsv"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZYS0BWTQJ2KS9G52AQMZ"

[[acceptance]]
text = "The runner drives the built `qz` and `cup` over the 787 full cases of quartzite, lithos and cuprite and writes `conformance/score.tsv` with case, refuse side and accept side. CI fails when a row gets worse, and the lists RUN and PENDING in qz/tests are gone."
bound = false
+++

Part of: Every case of the corpus runs and is scored.

Rules: lithos 11.11.

Red test: lithos-conformance::score::a_case_that_passed_may_not_fail.

285 full quartzite cases are in no Rust test, so expect many red rows: the table is the work list of all areas. The runner calls `lithos <verb> --format json`; until that command exists it calls qz and cup.
