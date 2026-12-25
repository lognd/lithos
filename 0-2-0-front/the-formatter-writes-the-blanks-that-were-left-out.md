+++
id = "01MAP51CVQ2CZPXRHFVAKBP36H"
title = "The formatter writes the blanks that were left out"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:19Z"
updated = "2026-12-25T08:28:19Z"
idempotency_key = "plan-1-0-F-131"
aliases = ["plan F-131"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/src/fmt.rs", "crates/regolith/regolith-syntax/tests/fmt.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YW5PVV8EKD1A3ZDXBZG7"

[[acceptance]]
text = "`static on:bool=false;on=not on;`, `a+b`, `x ,y` and `if a{` come out in the one layout. Each example with every optional blank taken out (the line breaks stay) comes back byte for byte as its formatted file."
bound = false
+++

Part of: The formatter gives each file its one layout and never changes a word.

Rules: lithos 3.2; quartzite 2.6.

Red test: regolith-syntax::fmt::a_file_without_blanks_gets_its_layout.

fmt.rs keeps the blanks that were written and never adds one, because it does not know what a token is for. With the tree it does.
