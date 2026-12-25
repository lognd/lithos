+++
id = "01MAP51FGAARK5MNPM8AN4XCQ7"
title = "Each kind of row says in one sentence what holds, and readers get it right"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:22Z"
updated = "2026-12-25T08:28:22Z"
idempotency_key = "plan-1-0-V-075"
aliases = ["plan V-075"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/src/sentences.rs"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/report.rs", "crates/quartzite/qz/src/sentences.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP4ZY752FPP575GXDZV0075"

[[acceptance]]
text = "One table holds the sentence of every check of 1.0 with its places for names and numbers. Ten readers who never saw the language explain the rows of the reports of hello, fade and bldc_esc, and 9 of 10 answers are right for each sentence; the poll is stored beside the table."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.4.

Red test: qz::report::every_check_has_its_sentence.

Rulings: V-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

Say what holds, with the number, then the limit: `task blink ends 3 us after its release, allowed are 500 ms`. A sentence that needs a word of the compiler to be true is wrong.
