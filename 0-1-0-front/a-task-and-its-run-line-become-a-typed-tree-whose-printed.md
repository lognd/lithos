+++
id = "01MAP4YSW8F8FQK3V2GWPGS3X6"
title = "A task and its run line become a typed tree whose printed form is fixed for all areas"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:54Z"
updated = "2026-12-25T08:26:54Z"
idempotency_key = "plan-1-0-F-012"
aliases = ["plan F-012"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs", "creates:crates/regolith/regolith-syntax/tests/tree.rs", "creates:crates/regolith/regolith-syntax/tests/tree/blink.txt"]
scope = ["crates/regolith/regolith-syntax/src/lib.rs", "crates/regolith/regolith-syntax/src/parser.rs", "crates/regolith/regolith-syntax/src/tree.rs", "crates/regolith/regolith-syntax/tests/tree.rs", "crates/regolith/regolith-syntax/tests/tree/blink.txt"]

[[acceptance]]
text = "The parser prints the tree of lines 20 and 21 of examples/blinky/blinky/blinky.qz byte for byte as tests/tree/blink.txt; every node has a span, and every token of the two lines lies in exactly one leaf."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: lithos 3.3; 13.4; quartzite 2.0, 20.1.

Red test: regolith-syntax::tree::the_tree_of_blink_and_its_run_line_is_the_fixed_text.

Rulings: F-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The shape on which E, N, C, H and V build: item, statement, expression, type, pattern, clause, error node. Written by hand on the entry splitter of parser.rs. The tree owns its text and borrows nothing.
