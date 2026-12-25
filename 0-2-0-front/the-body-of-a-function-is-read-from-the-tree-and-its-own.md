+++
id = "01MAP50NNNFC3R0T9RJKBT9SK5"
title = "The body of a function is read from the tree, and its own lexer and parser are deleted"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:27:55Z"
updated = "2026-12-25T08:27:55Z"
idempotency_key = "plan-1-0-F-043"
aliases = ["plan F-043"]
labels = ["1.0", "area-f"]
scope = ["crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-front/src/items/pct.rs", "crates/quartzite/quartzite-front/tests/fn_numerics.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YX0K198THXH682Q9S8PB"

[[links]]
kind = "blocked-by"
target = "01MAP50N4398DKVRAP39NM6VE6"

[[acceptance]]
text = "The lexer (enum T) and the parser (struct P) of items/fnbody.rs are gone; its statements come from the tree. The three functions of the motor program and every function case give the same interval summaries and the same code as before."
bound = false
+++

Part of: The checks of quartzite read the tree and never the text.

Rules: quartzite 15; 3.1.

Red test: quartzite-front::freeze::the_reader_of_functions_has_no_lexer.

fnbody.rs lines 373 to 720. Its trees E and St stay; one function turns a tree node into them. Release 3 changes the same file: land behind it.
