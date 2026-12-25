+++
id = "01MAP50CGQQTV4T2FEF1P66HYG"
title = "A store into a `let` is answered with `var` or `static`"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:46Z"
updated = "2026-12-25T08:27:46Z"
idempotency_key = "plan-1-0-F-095"
aliases = ["plan F-095"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/body.rs", "crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/tests/items.rs"]

[[acceptance]]
text = "`let k = false; k = true;` in a task or a function is refused at the store, names the line of the `let` and says `var k: bool = false;`. A store into a parameter and into a `const` say the same of theirs. Today the answer is that `k` is not in scope."
bound = false
+++

Part of: A name means one thing, and an unknown one is answered with the nearest.

Rules: quartzite 2.1 (`let` immutable; `var` mutable).

Red test: quartzite-front::items::a_store_into_a_let_says_var.

Rulings: F-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The body knows its `let` names; the search for the target of a store looks only at the statics. The new code is registered here, with its full case.
