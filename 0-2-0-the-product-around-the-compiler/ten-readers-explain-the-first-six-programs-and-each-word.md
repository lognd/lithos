+++
id = "01MAP51C0XPRSRMVZNTREH2RYM"
title = "Ten readers explain the first six programs, and each word that fails has a ticket"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:18Z"
updated = "2026-12-25T08:28:18Z"
idempotency_key = "plan-1-0-D-284"
aliases = ["plan D-284"]
labels = ["1.0", "area-d", "creates:tools/reader_poll.py", "creates:docs/records/reader_poll_1.md"]
scope = ["tools/reader_poll.py", "docs/records/reader_poll_1.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZEARBDVWGBGT00ZFYMF3"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVPATWMVCCW1YW5MB94Z"

[[acceptance]]
text = "The sheet has the six programs and forty questions with one right answer each, such as what happens when the button bounces. Ten readers with no other text answer. The table has the hits for each question and each word; under nine of ten a ticket names the word and the answers that were given."
bound = false
+++

Part of: 1.0 is frozen, tagged and can be trusted by the releases after it.

Rules: 1.0/00_scope.md X8.

Red test: docs/records/reader_poll_1.md.

Early on purpose: a word is cheap to change before M5. Readers are small models with an empty context, and people where there are some. Ask for the meaning first, and only then which word they had expected.
