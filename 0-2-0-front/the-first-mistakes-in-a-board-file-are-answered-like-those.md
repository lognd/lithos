+++
id = "01MAP51QTXQ1M7X82QQF80FZP0"
title = "The first mistakes in a board file are answered like those in a program"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:30Z"
updated = "2026-12-25T08:28:30Z"
idempotency_key = "plan-1-0-F-061"
aliases = ["plan F-061"]
labels = ["1.0", "area-f", "creates:crates/cuprite/cup/tests/first_mistakes.rs"]
scope = ["crates/cuprite/cuprite-front/src/board.rs", "crates/cuprite/cup/tests/first_mistakes.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP505FTBR52RAMXVNADGVED"

[[links]]
kind = "blocked-by"
target = "01MAP50ZQT0NTJAQMN10SJSTFF"

[[acceptance]]
text = "Sixteen edits of examples/hello_blink/board/blink_board.cup stand in a second file of answers: each wrong one has a code, a place and a fix; `r: 1000` asks for a unit of resistance instead of explaining torque and energy."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1; cuprite 7.3.

Red test: cup::first_mistakes::the_answers_are_the_committed_ones.

Edits: no `;`, unknown net kind, misspelt pin, part and head, no unit, `1k`, `1kR`, missing brace and comma, `+-`, plus-minus and micro signs, `/* */`, comma for `;`, one name twice.
