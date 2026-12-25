+++
id = "01MAP504NJQ9ZQXX1JZS8CNVBP"
title = "The tests of the six M1 examples run in CI, and one that is not executed fails the job"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:38Z"
updated = "2026-12-25T08:45:42Z"
idempotency_key = "plan-1-0-V-008"
aliases = ["plan V-008"]
labels = ["1.0", "area-v"]
scope = [".github/workflows/ci.yml", "crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP4ZEARBDVWGBGT00ZFYMF3"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHCWGRJ9BENJ65GNDS2T"

[[links]]
kind = "blocked-by"
target = "01MAP4ZJ81GRYKHS5N6P9X64CE"

[[links]]
kind = "blocked-by"
target = "01MAP4ZVPATWMVCCW1YW5MB94Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZX2KF9G2E001FB3V1BHP"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[links]]
kind = "blocked-by"
target = "01MAP5WM9RYRZVCDS1JWCEPXJ1"

[[acceptance]]
text = "CI checks, builds and tests a copy of each example with `cup` and `qz` of the same commit. The job is red when `not executed` is not 0 for blinky, hello_blink, hello, fade, button or adc_batt; the four larger ones stand in a list of exceptions that may only get shorter."
bound = false
+++

Part of: `qz test` executes the tests of the first six programs.

Rules: 28.3.

Red test: qz::examples::every_m1_example_executes_its_tests.

qz/tests/examples.rs builds the examples already and names bldc_esc, quad_fc, apogee_fc and grow_node apart.
