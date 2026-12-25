+++
id = "01MAP51B5KFDKWBX8X1DKYZ962"
title = "A number where a truth value stands is answered with the comparison to write"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:17Z"
updated = "2026-12-25T08:28:17Z"
idempotency_key = "plan-1-0-F-141"
aliases = ["plan F-141"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/qz/tests/fn_cases_full.rs", "conformance/quartzite/Q25207_logic_op_non_bool", "conformance/quartzite/Q25208_bitwise_op_on_bool"]

[[acceptance]]
text = "`if n { }`, `n and on`, `not n` and `on | on` in a task and in a function are Q25209, Q25207, Q25207 and Q25208 at the operand, with `n != 0` and `or` as the fix. The text on torque and energy no longer appears for a truth value."
bound = false
+++

Part of: Numbers, truth values and words are settled for 1.0.

Rules: quartzite 2.0, 4.

Red test: conformance/quartzite/Q25209_condition_not_bool.

Codes: Q25207 Q25208 Q25209.

Rulings: F-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

qz prints R25301 in tasks and `not built` in functions. The cases R25301__and_number_operand and __or_number_operand move to Q25207.
