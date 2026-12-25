+++
id = "01MAP4ZZ1XCVWQW92G7W8XC73V"
title = "A person is led through the bring-up steps of a board, and the answers become a record"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:32Z"
updated = "2026-12-25T08:27:32Z"
idempotency_key = "plan-1-0-V-101"
aliases = ["plan V-101"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/bench.rs", "creates:crates/quartzite/qz/tests/bench.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/qz/src/cli.rs", "conformance/quartzite/Q18215_observe_text_missing/**", "examples/hello_blink/blink/tests/**", "crates/quartzite/qz/src/bench.rs", "crates/quartzite/qz/tests/bench.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[links]]
kind = "blocked-by"
target = "01MAP4ZAQJ47BSJFE5G8AR4MAA"

[[links]]
kind = "blocked-by"
target = "01MAP4ZT21K1RAGAG6QW0A2SJC"

[[acceptance]]
text = '`qz test --bench` flashes the image and shows the steps of `test bringup for board` one by one; it takes yes, no or a number with its unit. The record is one text file with date, operator, serial number, image hash and netlist hash; `observe ""` is Q18215.'
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.4.

Red test: conformance/quartzite/Q18215_observe_text_missing.

Codes: Q18215.

Rulings: V-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Asking and recording are two functions, so that tests answer from a script. A value outside its band is recorded as it is and fails the step; a second try is a second record. The step form ends as `not executed` today.
