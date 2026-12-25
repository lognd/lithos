+++
id = "01MAP50AVFFARK4FMJ8BW4NWCV"
title = "A waiver of a rule that holds is reported at its place with the advice to delete it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:44Z"
updated = "2026-12-25T08:27:44Z"
idempotency_key = "plan-1-0-V-084"
aliases = ["plan V-084"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/cuprite/cuprite-board/src/e16.rs", "conformance/lithos/R25905_waiver_unused/**", "conformance/cuprite/R25905_waiver_unused__instance_other_slug/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZSS9KFPN76Q0TS0C602F"

[[acceptance]]
text = "`assumed(net_unreachable, ..)` on a net that a test point reaches, and `supervision.watchdog: optional assumed(..)` beside a watchdog, are both R25905 as a line of the report. A waiver of a rule that this toolchain does not check is an open row and not R25905."
bound = false
+++

Part of: Claims and waivers are counted, dated and answered by one thing each.

Rules: 27.4; lithos 4.6.

Red test: conformance/lithos/R25905_waiver_unused.

Codes: R25905.

Rulings: V-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

A line, not an error: a later release that proves more would else refuse a program that 1.0 accepted (rule R3 of V-Q3). Only cuprite-board/src/e16.rs raises the code today, as an error.
