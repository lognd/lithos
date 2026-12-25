+++
id = "01MAP5478Y5067VC6BKF9YT99M"
title = "The RP2040 runs periodic and event tasks on its user interrupts"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP541P43S5A2CZKSNPX66J7"
reporter = "logandapp"
created = "2026-12-25T08:29:52Z"
updated = "2026-12-25T08:46:08Z"
idempotency_key = "plan-1-0-C-132"
aliases = ["plan C-132"]
labels = ["1.0", "area-c", "creates:crates/quartzite/qz/tests/rp2040_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/src/facts/**", "crates/quartzite/qz/tests/rp2040_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53YM0PWSEYD7FF76TA0S5"

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP544A9VF8PYEVXE52RBEY7"

[[links]]
kind = "blocked-by"
target = "01MAP544KYA7MQ7Z53WMDM1HB5"

[[links]]
kind = "blocked-by"
target = "01MAP5X8E8ZJV29246D7AGRR95"

[[links]]
kind = "blocked-by"
target = "01MAP5X9CFHQ52QP2G5AYMWCYY"

[[links]]
kind = "blocked-by"
target = "01MAP5XAY9KYAVKBEMAE19A0DP"

[[acceptance]]
text = "With SysTick as tick at 1 kHz and the interrupts 26 to 31 as dispatch vectors an LED task of 500 ms changes its pin once in each period on the emulator, and a task of 1 ms interrupts one of 500 ms."
bound = false
+++

Part of: The runtime runs on the Cortex-M0+ of an RP2040.

Rules: 20.4.

Red test: qz::rp2040_run.rs::a_blink_on_the_rp2040_toggles_once_per_period.

PendSV is one more dispatch vector. The six user interrupts have no peripheral and are set pending in the NVIC. Only core 0 runs; core 1 stays in its boot loop.
