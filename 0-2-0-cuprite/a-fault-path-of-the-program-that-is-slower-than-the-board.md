+++
id = "01MAP51JXTQSHTE3J49P4RM188"
title = "A fault path of the program that is slower than the board allows is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:25Z"
updated = "2026-12-25T08:28:25Z"
idempotency_key = "plan-1-0-U-098"
aliases = ["plan U-098"]
labels = ["1.0", "area-u"]
scope = ["conformance/quartzite/C53807*/**", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/src/items/pwm.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP511CY76NHM7XNWVZPQ424"

[[links]]
kind = "blocked-by"
target = "01MAP5189WESFH2WQH7N1P73EB"

[[acceptance]]
text = "qz prints for esc.qz the longest time from a fault to `bridge off`, and it lies under the 8 ms of the board; with `within 1us` on the board the program is C53807 and names the slowest path; a timer taken with `break: .idle_levels` is refused; a path that waits for the watchdog counts its longest window of 250 ms."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.3 CU-B2; quartzite 23.

Red test: conformance/quartzite/C53807_panic_path_slow__cuprite.

Codes: C53807.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The bound itself belongs to area C (panics, supervision). Here: the comparison, the message and the two cases under conformance/quartzite. Their `allow` lists name retired codes.
