+++
id = "01MAP51DQQ49SPWQFCRYRAS6AB"
title = "Idle time costs nothing, and 100 ms of bldc_esc run in under two seconds"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:20Z"
updated = "2026-12-25T08:28:20Z"
idempotency_key = "plan-1-0-V-032"
aliases = ["plan V-032"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/**", "creates:crates/quartzite/qz/tests/test_speed.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/qz/src/runner.rs", ".github/workflows/ci.yml", "crates/quartzite/quartzite-world/src/**", "crates/quartzite/qz/tests/test_speed.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50RWCEMXE5JV6T2MAVCQ5"

[[links]]
kind = "blocked-by"
target = "01MAP514BVD5ZQ72MRM63TWTH7"

[[acceptance]]
text = "A release build of `qz test` on the gated host runs 100 ms of bldc_esc with its motor in under 2 s and 5 s of hello_blink in under 0.5 s, and prints instructions and model steps for each second."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 28.3.

Red test: qz::test_speed::idle_time_is_skipped.

Memory of the emulator is a BTreeMap of bytes and each instruction is decoded again each time. Measure first. A limit in seconds is flaky in a unit test: count skipped cycles there and measure seconds in CI.
