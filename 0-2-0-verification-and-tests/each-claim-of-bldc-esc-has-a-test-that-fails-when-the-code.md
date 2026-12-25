+++
id = "01MAP51DE2GHDC8AH2VDSA9KDC"
title = "Each claim of bldc_esc has a test that fails when the code for it is taken out"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:20Z"
updated = "2026-12-25T08:28:20Z"
idempotency_key = "plan-1-0-V-030"
aliases = ["plan V-030"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/esc_tests.rs"]
scope = ["examples/bldc_esc/firmware/tests/**", "examples/bldc_esc/firmware/prelude.qz", "crates/quartzite/qz/tests/esc_tests.rs"]

[[links]]
kind = "blocked-by"
target = "01M9VS89NNTMV1SQWRPCZ5VG5N"

[[links]]
kind = "blocked-by"
target = "01MAP50YM62WYF0926RN4FBKSY"

[[links]]
kind = "blocked-by"
target = "01MAP514BVD5ZQ72MRM63TWTH7"

[[links]]
kind = "blocked-by"
target = "01MAP518WVSCPBNF882FW1W0V4"

[[links]]
kind = "blocked-by"
target = "01MAP519ETCHTAFFWXND1H019T"

[[acceptance]]
text = "`i_bound_sweep` steps the current reference to plus and minus 30 A at three speeds, `vbus_clamp` brakes from full speed, `hard_fault` trips the driver, and all pass. In copies without the limit of the PID, the chopper or the break line the matching test fails."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: lithos 14.5.

Red test: qz::esc_tests::each_claim_has_a_test_that_can_fail.

Rulings: V-Q8 (docs/spec/quartzite/1.0/RULINGS.md).

The board bounds the phase current at 30 A: the clamp of the reference has to leave room for the overshoot, so this test may show that the gains of the example are wrong. Then the example changes, not the band.
