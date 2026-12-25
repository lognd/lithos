+++
id = "01MAP5386VJPC0PPSWET9D4JPM"
title = "The report says of each pyro channel who arms and fires it, in which mode, and how long lies between"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:20Z"
updated = "2026-12-25T08:29:20Z"
idempotency_key = "plan-1-0-E-077"
aliases = ["plan E-077"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/report.rs", "examples/apogee_fc/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP531B1NFKRTVS0M4SHR964"

[[links]]
kind = "blocked-by"
target = "01MAP5333HY725QK1BEYM3VKF0"

[[links]]
kind = "blocked-by"
target = "01MAP533CZ038T1XV7TP9DT9QP"

[[links]]
kind = "blocked-by"
target = "01MAP53635AJF5PEGGPCZHBBSD"

[[acceptance]]
text = "`qz build` of apogee_fc prints for pyro_a and pyro_b the two nets, the task and the mode, the least time from `arm` to `fire`, the hold time and what opens the channel; the lines `require one_shot .. proved_by` leave the board."
bound = false
+++

Part of: A pyro channel fires only after it was armed, in a mode that allows it, and every fault opens it.

Rules: 19.4.

Red test: qz::report::each_pyro_channel_has_its_line.

19.4 lists what the report prints. That arm and fire are two stores holds by construction: one store sets one pin, and the handle has one holder. So Q43020 is no code of 1.0.
