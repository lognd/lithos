+++
id = "01MAP52M1SXX2AX7QKZQ1Q1PGB"
title = "`.to(T, .check)` gives the value or a `RangeError` that the program has to handle"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:59Z"
updated = "2026-12-25T08:28:59Z"
idempotency_key = "plan-1-0-N-028"
aliases = ["plan N-028"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/convert.rs"]
scope = ["crates/quartzite/quartzite-mid/src/body/fnlower.rs", "crates/quartzite/quartzite-front/tests/outcome.rs", "crates/quartzite/quartzite-front/src/typer/convert.rs"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[links]]
kind = "blocked-by"
target = "01MAP50M4H3ED54T7Q7GCBHN3Q"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP52CWEJKP6SEGY336MC4B9"

[[acceptance]]
text = "`let k = x.to(u8, .check) catch return;` builds and takes the exit for exactly the values outside 0..=255 in a sweep of all `i16`; the line without a handler is refused by the rule for outcomes."
bound = false
+++

Part of: A value enters a place whole or by a written word.

Rules: 3.1; 15.3.

Red test: quartzite-front::outcome::a_checked_conversion_is_an_outcome.

Release 7 fixes the words: `catch` for a failed value, `orelse` for an absent one.
