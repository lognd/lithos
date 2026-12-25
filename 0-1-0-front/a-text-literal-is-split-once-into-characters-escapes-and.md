+++
id = "01MAP4ZHZ57J8YQ3APFB9QRKZD"
title = "A text literal is split once into characters, escapes and `{value:unit}` parts with their places"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:19Z"
updated = "2026-12-25T08:27:19Z"
idempotency_key = "plan-1-0-F-021"
aliases = ["plan F-021"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/text.rs"]
scope = ["crates/regolith/regolith-syntax/src/lexer.rs", "crates/regolith/regolith-syntax/tests/lexer.rs", "crates/regolith/regolith-syntax/src/text.rs"]

[[acceptance]]
text = '`"hello, world\n"` gives 13 bytes, the last 0x0A; `"{v:mV}"` gives the expression `v` and the unit `mV`, each with its place; an unknown escape and a `{` without `}` are refused at that character, not at the opening quote.'
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: lithos 3.2 Strings; quartzite 2.3.

Red test: regolith-syntax::lexer::a_text_is_split_into_its_parts.

hello needs it for `print`. The lexer keeps one token for a text; the parts are a function over that token. The escapes are the eight of the Strings row.
