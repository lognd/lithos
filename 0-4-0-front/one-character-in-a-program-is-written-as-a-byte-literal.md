+++
id = "01MAP54AZEKGR3517A6S3KSJ8G"
title = "One character in a program is written as a byte literal"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54AGG0744GVZ6DQHK7RNY"
reporter = "logandapp"
created = "2026-12-25T08:29:55Z"
updated = "2026-12-25T08:29:55Z"
idempotency_key = "plan-1-0-F-145"
aliases = ["plan F-145"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/src/lexer.rs", "docs/spec/lithos/03_syntax/grammar.ebnf.md", "crates/regolith/regolith-syntax/tests/lexer.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZHZ57J8YQ3APFB9QRKZD"

[[links]]
kind = "blocked-by"
target = "01MAP4ZKNWF6AAAD8P5R4W60V8"

[[acceptance]]
text = "The console of the winder compares a received byte with the literal of F-Q11; its value is a `u8`; a literal of two characters, an empty one and a letter outside ASCII are refused with the reason."
bound = false
+++

Part of: Numbers, truth values and words are settled for 1.0.

Rules: lithos 3.2; quartzite 2.3.

Red test: regolith-syntax::lexer::a_byte_literal_is_one_ascii_character.

Rulings: F-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

Without it the parser of a console is written in numbers (`b == 0x73`). Both engines and the lexer change together.
