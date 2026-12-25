+++
id = "01MAP514BVD5ZQ72MRM63TWTH7"
title = "A test says how a current or a speed settles, and a failure shows time and value"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:10Z"
updated = "2026-12-25T08:28:10Z"
idempotency_key = "plan-1-0-V-029"
aliases = ["plan V-029"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/esc_tests.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "crates/quartzite/qz/src/runner.rs", "examples/bldc_esc/firmware/tests/current_step.qz", "crates/quartzite/qz/tests/esc_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50TDQKXJAXDQ5SFVYW8GZ"

[[links]]
kind = "blocked-by"
target = "01MAP5114EEM4KTXN5SNZ851Y8"

[[links]]
kind = "blocked-by"
target = "01MAP511P1K4RESH39EBN152P2"

[[links]]
kind = "blocked-by"
target = "01MAP511YSYSZGNP29P6WHMFQ5"

[[links]]
kind = "blocked-by"
target = "01MAP5127K2MF8SXTTQP1GNCQP"

[[acceptance]]
text = "`expect settles: i_dq.d in 4.5A..=5.5A after 3ms` passes in current_step of bldc_esc. With kp divided by 10 it fails and prints value, band and time of the worst instant."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 28.4; lithos 11.2.

Red test: qz::esc_tests::current_step_settles_inside_its_band.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

current_step counts edges of one gate today and passes with any gain. `i_dq` is no name of the program: it comes from the plant `drive_a` of the board, see the interface names in lithos 14.5.4.
