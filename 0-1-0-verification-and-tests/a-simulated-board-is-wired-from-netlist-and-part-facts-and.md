+++
id = "01MAP4Z5NVWT5F8XED423ZM5S4"
title = "A simulated board is wired from netlist and part facts, and names what has no model"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:06Z"
updated = "2026-12-25T08:45:36Z"
idempotency_key = "plan-1-0-V-011"
aliases = ["plan V-011"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/board.rs"]
scope = ["crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/src/facts/mod.rs", "conformance/lithos/T50503_world_model_absent/**", "crates/quartzite/quartzite-world/src/board.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z2WFY3JZMBQWNXJPJDBR"

[[links]]
kind = "blocked-by"
target = "01MAP5WGKD40DJEMT64H86VZ16"

[[acceptance]]
text = "The board of hello_blink holds the blocks that its image touches, each with offsets and reset values from the block files. An access to a block or register without a model ends the test as not executed with T50503, the register and the source line; it is never a pass."
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 28.1; lithos 11.4.

Red test: conformance/lithos/T50503_world_model_absent.

Codes: T50503.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The register map comes from the block file, the behaviour is written by hand with the paragraph of the manual beside it: driver and model then share the map and nothing else. Do not call a table of the driver.
