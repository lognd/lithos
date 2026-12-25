+++
id = "01MAP537WRH3B396E4V10HNSG6"
title = "A written type has one `?` in front and one set behind, never an optional inside an outcome"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:29:20Z"
updated = "2026-12-25T08:29:20Z"
idempotency_key = "plan-1-0-E-033"
aliases = ["plan E-033"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/outcome.rs", "crates/quartzite/quartzite-front/tests/outcome.rs", "conformance/quartzite/_pending/Q25830*/**", "conformance/quartzite/Q25808*/**", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[acceptance]]
text = "`(?U)!E`, `?(U!E)` and `?(?U)!E` are refused at the inner type with the flat form as the edit, in a result, a parameter, a local, a static and with `!auto`; the six pending cases of Q25830 are full."
bound = false
+++

Part of: An outcome is one flat value from the function that returns it to the place that handles it.

Rules: 15.3; 23.1.

Red test: conformance/quartzite/_pending/Q25830_optional_and_error_nested.

Codes: Q25808 Q25830.

The cases move out of _pending; the list PENDING of fn_cases_full.rs shrinks. `?(?U)` is Q25808, the other two are Q25830. A type that comes in through a name is flattened, not refused (15.3).
