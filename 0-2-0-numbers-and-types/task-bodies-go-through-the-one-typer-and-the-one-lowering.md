+++
id = "01MAP50M4H3ED54T7Q7GCBHN3Q"
title = "Task bodies go through the one typer and the one lowering, with the images of before"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:54Z"
updated = "2026-12-25T08:27:54Z"
idempotency_key = "plan-1-0-N-015"
aliases = ["plan N-015"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/tree.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-mid/src/body/mod.rs", "crates/quartzite/qz/tests/examples.rs", "crates/quartzite/quartzite-front/tests/numerics.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50JMGEZ0GM4DQMYD909GG"

[[links]]
kind = "blocked-by"
target = "01MAP50KK0K3J0B8BSZ7Z0YMNP"

[[acceptance]]
text = "The images of blinky, hello_blink, fade, adc_batt and bldc_esc are byte for byte those of before, items/body.rs and the operator table of tree.rs are gone, and `let y = f(x);` takes a static, a let or a parameter `x`."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 20.1.

Red test: quartzite-front::numerics::a_static_is_an_argument_of_a_function.

`f(x)` with a static is R20201 today. Freeze the image bytes of the five programs in a test before the change. `pid`, readings and `commit` stay in rich.rs here and move in the next tickets.
