+++
id = "01MAP55WPRDZYXXA1FPACKRMSB"
title = "The formatter is stable, keeps every comment and leaves the tree as it was, for any layout"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5505M3YX66THCNHZ7VADQ"
reporter = "logandapp"
created = "2026-12-25T08:30:46Z"
updated = "2026-12-25T08:30:46Z"
idempotency_key = "plan-1-0-F-136"
aliases = ["plan F-136"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/tests/fmt.rs", "crates/regolith/regolith-syntax/src/fmt.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51HSE7TM1EJWHV5Y5WR3C"

[[links]]
kind = "blocked-by"
target = "01MAP55PEQPJPX1KKGCAMJ6FRB"

[[acceptance]]
text = "For every source file and 100,000 random layouts of them (blanks, line breaks and comments put in or taken out between tokens) a second run changes nothing, all comments are there in order, and the tree is the same but for its spans."
bound = false
+++

Part of: The formatter gives each file its one layout and never changes a word.

Rules: lithos 3.2.

Red test: regolith-syntax::fmt::random_layouts_come_out_the_same.

corpus_idempotent_and_token_preserving has this for the files as written. A comment between `x` and `;` or in an empty body is where formatters lose text.
