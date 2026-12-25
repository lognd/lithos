+++
id = "01MAP4YX0K198THXH682Q9S8PB"
title = "The statements of a task are read from the tree"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:57Z"
updated = "2026-12-25T08:26:57Z"
idempotency_key = "plan-1-0-F-042"
aliases = ["plan F-042"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/rich.rs", "crates/quartzite/quartzite-front/src/items/task.rs", "crates/quartzite/quartzite-front/src/items/elemorder.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YWER8FKP7WEX0X89EZ0F"

[[acceptance]]
text = "items/body.rs takes statements and conditions from the tree. The images of the examples have the same bytes before and after, and the scans of source text in body.rs, rich.rs and elemorder.rs are gone."
bound = false
+++

Part of: The checks of quartzite read the tree and never the text.

Rules: quartzite 20.1, 23.

Red test: quartzite-front::freeze::the_reader_of_task_bodies_takes_no_text.

body.rs has 2,448 lines, most of them meaning. Only the reading changes: the typed statements of types.rs stay as they are.
