+++
id = "01MAP5WGXAEFBB4FTVS275XT9B"
title = "A task reads an input as pressed or not, with direction, pull and polarity from the board"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:08Z"
updated = "2026-12-25T08:43:08Z"
idempotency_key = "plan-1-0-H-102"
aliases = ["plan H-102"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/tests/body.rs", "conformance/quartzite/Q07101*/**", "conformance/quartzite/Q03501_pin_role_unavailable/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[acceptance]]
text = "`task button(btn: Input, led: Output)` with `btn.pressed()` builds: the start writes the pull, then the mode, and a net that is low when its key is down (`active_low`) reads true; a net without `as gpio.in` is Q07101 and a pull that the pin does not have Q03501, both at the use; both cases run on both sides."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 5.1; 16.3.

Red test: quartzite-mid::body::a_low_pin_reads_pressed_on_an_active_low_net.

Codes: Q07101 Q03501.

Rulings: H-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

`bind_net` in board/mod.rs knows push_pull with gpio.out only. Netlist fields: as, pull, active, dir (~B2HQAKT (U-131)). `asserted()` is the same operation, for nets that are no keys. nFAULT of the motor (open_drain, pull outside) is the second test.
