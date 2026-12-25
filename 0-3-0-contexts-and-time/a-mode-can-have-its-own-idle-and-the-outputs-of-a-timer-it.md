+++
id = "01MAP52ZWJTSYWAZBW9CHFVRHH"
title = "A mode can have its own idle, and the outputs of a timer it stops are off meanwhile"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:29:11Z"
updated = "2026-12-25T08:29:11Z"
idempotency_key = "plan-1-0-C-124"
aliases = ["plan C-124"]
labels = ["1.0", "area-c", "creates:crates/quartzite/quartzite-mid/tests/sleep.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-mid/tests/sleep.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP52NSP7EM2DJS8EY68Z158"

[[links]]
kind = "blocked-by"
target = "01MAP52QGYXZHCWHJ0KMJ2JE05"

[[acceptance]]
text = "In grow_node a mode `night` with `stops [control]; idle: sleep(stop2);` sleeps while mode `day` keeps `wfi`. Entering `night` sets the outputs of tim1 and tim8 to their off levels before the first sleep, leaving it starts them again."
bound = false
+++

Part of: A program sleeps in a mode of the part and loses nothing it needs.

Rules: 20.4; 20.6.

Red test: quartzite-mid::sleep.rs::entering_a_sleeping_mode_turns_its_pwm_outputs_off.

Rulings: C-Q10 (docs/spec/quartzite/1.0/RULINGS.md).

A PWM timer that stops with its output high keeps a heater on. The off level is the one of the panic path. The check Q34421 runs for each mode with the contexts of that mode.
