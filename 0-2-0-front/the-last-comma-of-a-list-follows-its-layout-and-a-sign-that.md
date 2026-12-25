+++
id = "01MAP51HSE7TM1EJWHV5Y5WR3C"
title = "The last comma of a list follows its layout, and a sign that does nothing goes"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:24Z"
updated = "2026-12-25T08:28:24Z"
idempotency_key = "plan-1-0-F-132"
aliases = ["plan F-132"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/src/fmt.rs", "crates/regolith/regolith-syntax/tests/fmt.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51CVQ2CZPXRHFVAKBP36H"

[[acceptance]]
text = "The formatter adds the comma after the last entry of a record, list or argument list whose closer stands on its own line, and takes it away otherwise. `if (on) {` becomes `if on {`, `};` behind a body becomes `}`, and the last statement of a task gets the `;` it lacks."
bound = false
+++

Part of: The formatter gives each file its one layout and never changes a word.

Rules: quartzite 2.6 (Record blocks); lithos 3.2.

Red test: regolith-syntax::fmt::the_last_comma_follows_the_layout.

Check 3 of the grammar page says which bodies take commas; ask the tree, not the bracket.
