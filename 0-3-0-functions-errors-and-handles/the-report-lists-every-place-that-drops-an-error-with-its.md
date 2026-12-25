+++
id = "01MAP53K7SWA44Q5Y4XDE184AF"
title = "The report lists every place that drops an error, with its file and line"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:31Z"
updated = "2026-12-25T08:29:31Z"
idempotency_key = "plan-1-0-E-049"
aliases = ["plan E-049"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/qz/src/report.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/qz/tests/report.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZQVFFD0RG1QMYWDG7NKX"

[[links]]
kind = "blocked-by"
target = "01MAP52CWEJKP6SEGY336MC4B9"

[[links]]
kind = "blocked-by"
target = "01MAP52KE95R90RXHPCPV7KA34"

[[acceptance]]
text = "For a program with `catch 0`, `orelse return`, a `_` arm over errors and `on .error -> ignore(..)` the report prints four lines, each with file, line and what is dropped there, and no line for a `try`."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 39.2; 23.1.

Red test: qz::report::every_place_that_drops_an_error_is_listed.

G11 asks for this list. A `match` with an arm for each error drops nothing. It replaces the lints Q29902 and Q29903, which are 1.x.
