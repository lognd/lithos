+++
id = "01MAP52YEQNSM1791V80JY6F84"
title = "A number becomes an enum only through a check"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:29:10Z"
updated = "2026-12-25T08:29:10Z"
idempotency_key = "plan-1-0-N-070"
aliases = ["plan N-070"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/convert.rs", "creates:crates/quartzite/quartzite-front/tests/enums.rs"]
scope = ["conformance/lithos/R25006_restricted_unchecked/**", "crates/quartzite/quartzite-front/src/typer/convert.rs", "crates/quartzite/quartzite-front/tests/enums.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51XKYK61NYXQFVRPJPMNS"

[[links]]
kind = "blocked-by"
target = "01MAP52M1SXX2AX7QKZQ1Q1PGB"

[[acceptance]]
text = "`raw.to(Mode, .check)` gives the member, or `RangeError` for the pattern 3 of a `u2` with three members; without the word it is R25006, and `m.bits()` is the number."
bound = false
+++

Part of: A state has a name and a frame of bytes has a shape.

Rules: 4.1; 6.1.

Red test: conformance/lithos/R25006_restricted_unchecked.

Codes: R25006.

An enum with all patterns used needs no check, but keeps the word: a member added later would change the meaning.
