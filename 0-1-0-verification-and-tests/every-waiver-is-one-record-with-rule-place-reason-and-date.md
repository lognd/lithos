+++
id = "01MAP4ZSS9KFPN76Q0TS0C602F"
title = "Every waiver is one record with rule, place, reason and date, whatever form it has"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:27Z"
updated = "2026-12-25T08:27:27Z"
idempotency_key = "plan-1-0-V-082"
aliases = ["plan V-082"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/src/runner.rs", "crates/cuprite/cuprite-front/src/waiver.rs", "conformance/lithos/R25904_waiver_expired/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZMH31YZN1EEZFKSZF66N"

[[acceptance]]
text = "The report of hello_blink lists each `assumed(..)`, `assume(..)`, `unsafe`, `#[allow]` and skipped test with rule, reason and date. One past its date is R25904, a line in `check` and an error in the release; the date of the check can be given and stands in no output file."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4; lithos 4.6.

Red test: conformance/lithos/R25904_waiver_expired.

Codes: R25904.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

expired_waivers in qz/src/source.rs reports today, but a skipped test prints `its expiry is not checked`. T10101 advises a slug inside `assumed(..)` that its own accept case does not write.
