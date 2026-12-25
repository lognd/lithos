+++
id = "01MAP51NHY80FWRD06JR5PXKJS"
title = "A wrong setting of the PID controller is refused at the argument that is wrong"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:28Z"
updated = "2026-12-25T08:28:28Z"
idempotency_key = "plan-1-0-V-089"
aliases = ["plan V-089"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-front/src/items/constval.rs", "conformance/quartzite/Q26503_aw_kind_reserved/**", "conformance/quartzite/Q26504_aw_gain_out_of_range/**", "conformance/quartzite/Q26505_pid_limits_invalid/**"]

[[acceptance]]
text = "In bldc_esc `aw: conditional` is Q26503, `back_calc(0Hz)` and `back_calc(60000Hz)` at a period of 50 us are Q26504 with the products 0 and 3, and `limits: 12V..=-12V` is Q26505, each at its argument. Both sides of the three cases pass."
bound = false
+++

Part of: The controllers of the reference programs are checked where they are written.

Rules: 34.0.

Red test: conformance/quartzite/Q26503_aw_kind_reserved.

Codes: Q26503 Q26504 Q26505.

Seen on main: both gains pass with exit 0, the other two end as `not built`. The full case of Q26503 writes PidCfg<A, V> without a representation and stops there: give it A<fixed<i16, 11>>.
