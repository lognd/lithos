+++
id = "01MAP52P2Z4Z5F337VERKC2ZN6"
title = "The gate driver is switched on after the first good readings and off at any trouble"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:01Z"
updated = "2026-12-25T08:45:51Z"
idempotency_key = "plan-1-0-D-113"
aliases = ["plan D-113"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/esc_starts.rs"]
scope = ["examples/bldc_esc/firmware/**", "crates/quartzite/qz/tests/esc_starts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50W811H7X4V8J2WGZ4BZ7"

[[links]]
kind = "blocked-by"
target = "01MAP50Y1TCBE7TCAA7WCJFQHW"

[[links]]
kind = "blocked-by"
target = "01MAP50YM62WYF0926RN4FBKSY"

[[links]]
kind = "blocked-by"
target = "01MAP51XKYK61NYXQFVRPJPMNS"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[acceptance]]
text = "`drv_en` goes high when the supply is in its range and both current readings lie within 0.5 A of zero. It goes low when nFAULT falls, the supply leaves its range or three readings in a row fail. On the simulated board no gate moves before it is high."
bound = false
+++

Part of: The motor program has a stable loop and turns a motor.

Rules: quartzite 5.1, 6.1.

Red test: qz::esc_starts::no_gate_moves_before_the_driver_is_on.

Rulings: D-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

Nothing writes drv_en today and the board holds it low: the motor can never turn. The panic path has its own way to switch off (area E).
