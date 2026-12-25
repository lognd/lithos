+++
id = "01MAP50430MA5Q9W61VZ8NMKZE"
title = "A waiver on a board needs a reason and an end date, and is counted"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:37Z"
updated = "2026-12-25T08:27:37Z"
idempotency_key = "plan-1-0-U-113"
aliases = ["plan U-113"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/waiver.rs", "crates/cuprite/cuprite-board/src/e16.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZXBK18G33DEMS5JENSDF"

[[acceptance]]
text = '`assumed(<slug>, because: "..", expires: "2027-03-01")` closes exactly the open row it names and is listed; without reason or date, for a refusal, for an unknown slug or after its date it is refused; the count joins the `waivers` ceiling of the workspace.'
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.5; lithos 4.6.

Red test: cup::cli::an_expired_waiver_is_refused.

Rulings: U-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

waiver.rs reads the form; check_waivers (e16.rs) knows one slug. The date must come from a flag or the release, never from the clock of the machine, or two runs of one tree differ.
