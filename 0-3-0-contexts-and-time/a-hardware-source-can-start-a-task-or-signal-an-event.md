+++
id = "01MAP52GRTM8H7CN97V4EZNAHB"
title = "A hardware source can start a task or signal an event without a handler body"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51Y5TF02BDN5GXK2DKC6C"
reporter = "logandapp"
created = "2026-12-25T08:28:56Z"
updated = "2026-12-25T08:28:56Z"
idempotency_key = "plan-1-0-C-027"
aliases = ["plan C-027"]
labels = ["1.0", "area-c"]
scope = ["crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/src/rt/**", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5270KARRM0X0HG9N0AEV2"

[[links]]
kind = "blocked-by"
target = "01MAP52BNGHZ1RBGK6TYM4KJBH"

[[acceptance]]
text = "`board.tim1.update -> run sample() budget 5us;` releases `sample` at each update, and an arrow to an `event` sets its latch; neither has a handler in the source text. The `adc1.eos` arrows of the examples use the same path and keep their bytes."
bound = false
+++

Part of: An arrow starts a handler, a task or an event from a source of the part.

Rules: 20.1; 22.2.

Red test: quartzite-mid::runtime.rs::a_timer_update_releases_its_task.

~GQPSGPN built this path for `adc1.eos` alone (`event` in rt/units.rs). Make it the general one: clear, count the release, raise the level of the task.
