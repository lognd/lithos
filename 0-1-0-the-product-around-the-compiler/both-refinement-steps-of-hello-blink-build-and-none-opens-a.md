+++
id = "01MAP50573V4VS8ZG9S1CX1K3J"
title = "Both refinement steps of hello_blink build, and none opens a bringup profile"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:39Z"
updated = "2026-12-25T08:27:39Z"
idempotency_key = "plan-1-0-D-104"
aliases = ["plan D-104"]
labels = ["1.0", "area-d"]
scope = ["examples/hello_blink/**", "crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZD6BW08GC8RG8QRK37ZK"

[[acceptance]]
text = "refinement/step1 is the shortest program that blinks, refinement/step2 adds the test and the measured period. Both check and build, each with a line on what the step adds. No file under examples/ contains `profile(bringup)`."
bound = false
+++

Part of: The first six programs are short, run on a board one can buy, and read easily.

Rules: quartzite 0.5.

Red test: qz::examples::each_refinement_step_builds.

step1_bringup/blink.qz begins with the directive, which qz refuses: no test ever built this directory.
