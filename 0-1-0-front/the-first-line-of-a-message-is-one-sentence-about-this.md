+++
id = "01MAP4ZWGKGFE6REDFCFWEANM2"
title = "The first line of a message is one sentence about this program, never the text of the rule"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:30Z"
updated = "2026-12-25T08:27:30Z"
idempotency_key = "plan-1-0-F-052"
aliases = ["plan F-052"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-diag/src/render.rs", "crates/regolith/regolith-diag/src/registry.rs", "crates/regolith/regolith-diag/tests/render.rs", "crates/quartzite/quartzite-front/src/items/mod.rs", "crates/quartzite/quartzite-front/src/items/rich.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTABTMDFJPGTBV9K0DTG"

[[acceptance]]
text = '`fn f(x: Nope) { }` says that `Nope` is no type (today it prints the words `<name>` and `<span>`); no message holds an open `<..>` or a Markdown `\|`, and none prints the text of a rule: a code without a sentence of its own prints the note of its place in the first line.'
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1 (text form); 13.11.

Red test: regolith-diag::render::an_open_placeholder_is_never_printed.

Rulings: F-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

`diag_at` in items/mod.rs builds a diagnostic without arguments; tests/diag.rs has one input per code, so a second place that raises the code goes unseen. The rule text moves to `lithos explain`.
