+++
id = "01MAP50Y1TCBE7TCAA7WCJFQHW"
title = "The current loop of the motor is stable at every voltage and speed of its motor"
type = "bug"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:04Z"
updated = "2026-12-25T08:28:04Z"
idempotency_key = "plan-1-0-D-111"
aliases = ["plan D-111"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/esc_loop.rs"]
scope = ["examples/bldc_esc/firmware/prelude.qz", "conformance/lithos/differential/**", "conformance/quartzite/_examples/valid/app_g_111.qz", "docs/spec/lithos/14_implementation_plan/14_5_first_vertical_slice.md", "docs/spec/quartzite/08_appendices/app_g_worked_examples.md", "crates/quartzite/qz/tests/esc_loop.rs"]

[[acceptance]]
text = "With kp 0.22[V/A] and ki 600[V/(A*s)] the largest pole radius over the band of the motor is at most 0.95 for 18 V to 30 V and 0 to 600 rad/s. With 0.8 and 1200 it is 1.05 to 1.16 at 24 V and up to 1.31, and the test is red. Program, 14.5 and appendix G show the same numbers."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: lithos 14.5.5, 4.12.

Red test: qz::esc_loop::the_current_loop_is_stable_over_its_box.

Defect 2. Three states: current, last voltage, integrator, with one period of delay and the coupling of the turning frame. My script gives 0.876 at 24 V and 0.946 over the whole box. The gains stand in 15 files (grep `1200[V/`).
