+++
id = "01MAP52DF220KY5VKM4WQJXB43"
title = "An integer and an `f32` meet only through `.to`, which says how it rounds"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51WXGT9TWZSSZBZ5SEQF4"
reporter = "logandapp"
created = "2026-12-25T08:28:52Z"
updated = "2026-12-25T08:28:52Z"
idempotency_key = "plan-1-0-N-057"
aliases = ["plan N-057"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/float.rs"]
scope = ["crates/quartzite/qz/tests/numeric_cases.rs", "conformance/quartzite/Q25502_implicit_int_float_conversion*/**", "conformance/quartzite/Q25504_int_to_float_rounding_missing*/**", "crates/quartzite/quartzite-front/src/typer/float.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52A4Q99A08SCGNR9QTXJR"

[[acceptance]]
text = "`n + x` is Q25502, `u32.to(f32)` is Q25504 and builds with `.round`, `x.to(u16, .round, .sat)` gives 0 and 65535 at the ends and the exact nearest value on 100,000 random inputs."
bound = false
+++

Part of: `f32` is a number like the others on a part with a floating point unit.

Rules: 9.1.

Red test: conformance/quartzite/Q25504_int_to_float_rounding_missing.

Codes: Q25502 Q25504.

Rulings: N-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

A cast of a float that does not fit is undefined in C and 0 or the end value on ARM: here a range word is always asked for.
