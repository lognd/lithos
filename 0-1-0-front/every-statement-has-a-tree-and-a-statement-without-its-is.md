+++
id = "01MAP4YTP0EZTCGCMJ4P806389"
title = "Every statement has a tree, and a statement without its `;` is refused at its own end"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:55Z"
updated = "2026-12-25T08:26:55Z"
idempotency_key = "plan-1-0-F-015"
aliases = ["plan F-015"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs"]
scope = ["crates/regolith/regolith-syntax/src/parser.rs", "crates/regolith/regolith-syntax/src/check.rs", "crates/regolith/regolith-syntax/tests/parser.rs", "crates/regolith/regolith-syntax/src/tree.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YT4RMJ54V0M7Y3DVP0ZA"

[[links]]
kind = "blocked-by"
target = "01MAP4YTDEV1A0WPWTZVSKJ50K"

[[acceptance]]
text = "The bodies of the six programs print as committed trees. With the `;` after `on = not on` deleted there is one message, at the end of that line, whose fix is `;`; the same holds for a `let`, a `use` and a run line. An open `(` or `{` is refused at the bracket, `static on = false;` at `=` for its missing type, `if on led.set(on);` for its braces."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: quartzite 2.0, 2.1; lithos 3.1 principle 6.

Red test: regolith-syntax::tree::a_missing_semicolon_is_reported_where_it_belongs.

A `use` line without `;` swallows the policy block today: two false messages (Q37209, Q07216). A last expression without `;` is the value of a body: the grammar accepts it and qz refuses it; the grammar decides. New codes: F-Q3.
