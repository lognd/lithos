+++
id = "01MAP51K6Q2137GNS8TMJZXSRH"
title = "A controller gain with a scaled or a wrong unit no longer gives a wrong image without a word"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:26Z"
updated = "2026-12-25T08:28:26Z"
idempotency_key = "plan-1-0-D-112"
aliases = ["plan D-112"]
labels = ["1.0", "area-d"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-mid/tests/pid.rs"]

[[acceptance]]
text = "In bldc_esc `kp: 800[mV/A]` gives the image of `0.8[V/A]`. `kp: 0.8[A/V]`, `kp: 0.8[V]`, `limits: -12A..=12A` and `aw: back_calc(0.5s)` are R25301 at the value. All five pass with exit 0 today."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: lithos 4.12; quartzite 7.1.

Red test: quartzite-mid::pid::a_gain_in_millivolts_is_the_same_gain.

Found by area F. `quantity` in constval.rs keeps the number of a bracketed unit as written, `exact_of` in pid.rs drops the unit. It goes away when pid is written in quartzite, but the motor is built before that.
