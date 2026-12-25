+++
id = "01MAP54YPFXE26RRDF1W7H1J34"
title = "One million random programs of numbers break no rule and give the exact value"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP54Y79XVNXGFS6H1HQ1S4F"
reporter = "logandapp"
created = "2026-12-25T08:30:16Z"
updated = "2026-12-25T08:30:16Z"
idempotency_key = "plan-1-0-N-063"
aliases = ["plan N-063"]
labels = ["1.0", "area-n", "creates:crates/quartzite/qz/tests/number_fuzz.rs", "creates:tools/number_ref.py"]
scope = ["crates/quartzite/quartzite-front/src/items/fneval.rs", "crates/quartzite/qz/tests/number_fuzz.rs", "tools/number_ref.py"]

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[links]]
kind = "blocked-by"
target = "01MAP51ZRGPY5DQNNCVXSJ5DKJ"

[[links]]
kind = "blocked-by"
target = "01MAP523Z1C8F607ZE79D7YVR9"

[[links]]
kind = "blocked-by"
target = "01MAP529V9F6CSD46XKWD2KWE7"

[[links]]
kind = "blocked-by"
target = "01MAP52DR9FAF91TFJ4ZSQN0R9"

[[links]]
kind = "blocked-by"
target = "01MAP54THCFTJG48XM0HCR1SGJ"

[[acceptance]]
text = "The nightly job makes a million programs with statics, tests, conversions, arrays and `f32`; each accepted one gives in the emulator the value of the exact evaluator, each verdict equals that of the reference typer, and a planted wrong rounding is found in the first 1,000."
bound = false
+++

Part of: The rules of numbers are frozen, tested by machines and written once.

Rules: 39.2.

Red test: qz::number_fuzz::a_planted_fault_is_found.

Exit criteria of 1.0: one million random programs, one million random functions. The reference typer is the Python program that the answers to N-Q2 and N-Q3 bring, not the Rust code.
