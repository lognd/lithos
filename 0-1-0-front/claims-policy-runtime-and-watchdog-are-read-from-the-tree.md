+++
id = "01MAP4YWER8FKP7WEX0X89EZ0F"
title = "Claims, `policy`, `runtime` and `watchdog` are read from the tree"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:57Z"
updated = "2026-12-25T08:26:57Z"
idempotency_key = "plan-1-0-F-041"
aliases = ["plan F-041"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/tree.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/policy.rs", "crates/quartzite/quartzite-front/src/items/runtime.rs", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[acceptance]]
text = "The values of items/tree.rs are made from the typed tree. The checked items of all examples print the same before and after. `not built` names a construct (`a bound as a policy value`), never a token such as `..=` or `end of entry`."
bound = false
+++

Part of: The checks of quartzite read the tree and never the text.

Rules: lithos 13.4.

Red test: quartzite-front::items::a_refused_form_is_named_as_a_construct.

tree.rs builds its value type `V` from tokens; keep `V` for now and fill it from the tree: all readers of claims move at once.
