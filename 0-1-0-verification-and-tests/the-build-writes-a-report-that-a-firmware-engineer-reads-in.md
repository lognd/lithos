+++
id = "01MAP4ZQVFFD0RG1QMYWDG7NKX"
title = "The build writes a report that a firmware engineer reads in one minute, as text and JSON"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:25Z"
updated = "2026-12-25T08:27:25Z"
idempotency_key = "plan-1-0-V-070"
aliases = ["plan V-070"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/report.rs", "docs/using_qz.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZNC9QP865W9FBA735JFN"

[[links]]
kind = "blocked-by"
target = "01MAP4ZNN2TS0CWFTS2B5K7YFF"

[[acceptance]]
text = "`report.txt` of hello_blink starts with one line of counts and has the sections of V-Q4 with one sentence for each row; `report.json` holds the same rows. Two builds give equal bytes, and the reports of the six M1 programs are golden files."
bound = false
+++

Part of: One list of rows carries every answer of a build.

Rules: 27.4.

Red test: qz::report::the_report_of_hello_blink_is_the_golden_text.

Rulings: V-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

qz writes .elf, .lir and .annotation.json today and no report. No date, no path of the host and no duration may stand in it. One printer for both files, or they drift apart.
