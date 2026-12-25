+++
id = "01MAP51JBEXDZTRTRQJQ0XTVRS"
title = "A program whose dead time is shorter than its bridge needs is refused"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50S4WP16V81319S4K203Q"
reporter = "logandapp"
created = "2026-12-25T08:28:25Z"
updated = "2026-12-25T08:28:25Z"
idempotency_key = "plan-1-0-U-092"
aliases = ["plan U-092"]
labels = ["1.0", "area-u"]
scope = ["crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "conformance/quartzite/C53703*/**", "crates/quartzite/qz/tests/pwm_cases.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP50WSSV3P95Q6SSJ5FZ9JN"

[[acceptance]]
text = "esc.qz with `dead_time: 95ns..=105ns` passes on all four channels; `20ns..=30ns` is C53703 at the argument and prints 91 ns and the bridge; what is compared is the time of the register value at the fast end of the timer clock, not the time that was asked for."
bound = false
+++

Part of: The motor board tells the program its times and limits, and the program is checked against them.

Rules: 7.5 H9; quartzite 5.1a.

Red test: conformance/quartzite/C53703_dead_time_short__cuprite.

Codes: C53703.

Rulings: U-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The bridge of a channel is already known (PwmChannel.bridge). `__clock_tolerance` and `__margin_zero_note` become full; `__combine_max` is 1.x; the copy under conformance/galena goes with galena.
