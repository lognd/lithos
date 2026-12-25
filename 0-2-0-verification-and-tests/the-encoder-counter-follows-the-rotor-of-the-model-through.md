+++
id = "01MAP511YSYSZGNP29P6WHMFQ5"
title = "The encoder counter follows the rotor of the model through turns in both directions"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:08Z"
updated = "2026-12-25T08:28:08Z"
idempotency_key = "plan-1-0-V-026"
aliases = ["plan V-026"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/timer.rs", "creates:crates/quartzite/quartzite-world/src/encoder.rs", "creates:crates/quartzite/quartzite-world/tests/encoder.rs"]
scope = ["crates/quartzite/quartzite-world/src/st/timer.rs", "crates/quartzite/quartzite-world/src/encoder.rs", "crates/quartzite/quartzite-world/tests/encoder.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50W811H7X4V8J2WGZ4BZ7"

[[acceptance]]
text = "At 3000 rpm forwards and backwards the count of TIM3 gives the angle of the model within one count over ten turns, without a jump where it wraps. With lines A and B swapped the angle runs backwards and current_step fails."
bound = false
+++

Part of: The motor of bldc_esc turns in a test.

Rules: 12.1; 14.4.

Red test: quartzite-world::encoder::count_and_angle_agree_in_both_directions.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Quadrature edges come from the angle of the motor as events, four for each line. The program reads the count as rot2<u16>: look in quartzite-front/src/items/count.rs which reload the claim writes.
