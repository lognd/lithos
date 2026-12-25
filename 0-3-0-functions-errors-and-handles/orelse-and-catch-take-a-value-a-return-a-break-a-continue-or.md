+++
id = "01MAP52CWEJKP6SEGY336MC4B9"
title = "`orelse` and `catch` take a value, a `return`, a `break`, a `continue` or a block that leaves"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:52Z"
updated = "2026-12-25T08:28:52Z"
idempotency_key = "plan-1-0-E-043"
aliases = ["plan E-043"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/body.rs", "conformance/quartzite/Q25815*/**", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MANVH21QDDTK16Y4QZS1H9GF"

[[links]]
kind = "blocked-by"
target = "01MANVH9QZG1D8FH12KDBQVA4G"

[[links]]
kind = "blocked-by"
target = "01MAP521SFSZSCS9WYGBVH3HST"

[[links]]
kind = "blocked-by"
target = "01MAP5280GGR6HM5ZRAHG8TABZ"

[[acceptance]]
text = "`let v = read(raw) catch 0;`, `catch continue` in a `for` and `catch { led.set(true); return; }` give the table values; both sides of Q15801 and Q25815 pass, and the stub Q25815 __orelse_return is full."
bound = false
+++

Part of: Every error is handled, passed on or listed; none is dropped in silence.

Rules: 15.5.

Red test: conformance/quartzite/Q25815_outcome_op_on_non_outcome.

Codes: Q15801 Q25815.

Release 7 builds `catch return` and the choice between the two words. The value behind the word is evaluated only when it is needed. A block that can reach its end gives no value: refuse it at its brace.
