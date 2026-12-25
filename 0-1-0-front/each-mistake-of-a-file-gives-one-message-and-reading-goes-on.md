+++
id = "01MAP508VSNKTRZ3PSSAP43VMF"
title = "Each mistake of a file gives one message, and reading goes on behind it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:42Z"
updated = "2026-12-25T08:27:42Z"
idempotency_key = "plan-1-0-F-017"
aliases = ["plan F-017"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/src/parser.rs", "crates/regolith/regolith-syntax/src/check.rs", "crates/regolith/regolith-syntax/tests/parser.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YTP0EZTCGCMJ4P806389"

[[acceptance]]
text = "A C loop `for (int i = 0; i < 8; i++) { }` in a task gives one message (three today), a typographic quote one (two today). A file with four mistakes in four items gives four messages in line order, and the tree keeps an error node for each."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: R10201 (resume rule); lithos 13.11.

Red test: regolith-syntax::parser::four_mistakes_give_four_messages.

Resume at the next `;` or balanced `}` of the depth of the mistake, or at an item head that starts a line. The editor server of area D reads the tree of a broken file: an item without mistakes stays whole.
