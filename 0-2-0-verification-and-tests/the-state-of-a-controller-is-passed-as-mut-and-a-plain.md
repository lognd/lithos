+++
id = "01MAP51P42HC4ZWGY6MFRJYGMS"
title = "The state of a controller is passed as `&mut`, and a plain borrow of it is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:29Z"
updated = "2026-12-25T08:28:29Z"
idempotency_key = "plan-1-0-V-091"
aliases = ["plan V-091"]
labels = ["1.0", "area-v"]
scope = ["crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-mid/tests/pid.rs", "examples/bldc_esc/firmware/esc.qz", "examples/quad_fc/firmware/fc.qz", "examples/grow_node/firmware/grow.qz", "docs/spec/quartzite/07_systems_and_kernel/s34_lti_systems_s_domain_z_domain_realization_certif/01_34_0_what_is_language_and_what_is_library.md"]

[[acceptance]]
text = "`std.control.pid(e, cfg_d, &mut st_d, pwm.sat)` is the only form in examples, cards and section 34. `&st_d` is refused at the argument with the form to use, and the image of bldc_esc keeps its bytes."
bound = false
+++

Part of: The controllers of the reference programs are checked where they are written.

Rules: 34.0; 19.2.

Red test: quartzite-mid::pid::a_plain_borrow_of_the_state_is_refused.

Rulings: V-Q13 (docs/spec/quartzite/1.0/RULINGS.md).

Defect 92: the function updates its state through a shared borrow. Three programs write the old form: bldc_esc, quad_fc and grow_node. Change text, cases and crates in one commit.
