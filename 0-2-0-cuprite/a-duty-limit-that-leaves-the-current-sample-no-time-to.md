+++
id = "01MAP51JMK37BQTCKCT1D88VVZ"
title = "A duty limit that leaves the current sample no time to settle is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:25Z"
updated = "2026-12-25T08:28:25Z"
idempotency_key = "plan-1-0-U-094"
aliases = ["plan U-094"]
labels = ["1.0", "area-u"]
scope = ["conformance/quartzite/C53701*/**", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/board/transfer.rs", "crates/quartzite/qz/tests/pwm_cases.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP50X2R4PTY3B9600NG936X"

[[acceptance]]
text = "esc.qz with `max: 88%` passes; `max: 95%` is C53701 at the argument and prints the window of 1.15 us and the need of 2.26 us; a timer that counts `.edge` on a board that states `align: .center` is refused with both words."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.5 H1; quartzite 5.1a.

Red test: conformance/quartzite/C53701_settle_window.

Codes: C53701.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Allowed duty = 1 - (t_valid + t_sample - t_after_valley + t_dead) x 2 x 20 kHz = 0.906 (7.19). The `require duty_max` lines of the board only restate it and go with U-Q2.
