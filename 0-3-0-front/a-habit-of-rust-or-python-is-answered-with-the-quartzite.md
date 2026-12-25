+++
id = "01MAP536E8D6DG0JTEMEGX6N8M"
title = "A habit of Rust or Python is answered with the quartzite form"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP52387CME3BH0T18KQ3AZ6"
reporter = "logandapp"
created = "2026-12-25T08:29:18Z"
updated = "2026-12-25T08:29:18Z"
idempotency_key = "plan-1-0-F-075"
aliases = ["plan F-075"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv", "creates:crates/quartzite/qz/tests/first_mistakes/answers.txt"]
scope = ["crates/regolith/regolith-syntax/src/check.rs", "docs/spec/lithos/registry/spellings.tsv", "crates/quartzite/qz/tests/first_mistakes/answers.txt"]

[[links]]
kind = "blocked-by"
target = "01MAP516WS0JS22F1MRNKBM36Z"

[[acceptance]]
text = "`let mut`, `x as u8`, `x?`, `.unwrap()`, `Some(x)`, `None`, `Ok(x)`, `Err(e)`, `Result<T, E>`, `fn f() -> ()`, `println!`, `def f():`, `elif`, `True`, `import`, `lambda` and a body without braces each give one message with the line to write."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: quartzite 2.6; 23.1.

Red test: qz::first_mistakes::the_habits_of_rust_and_python_are_answered.

`import math` is R10201 today and `mod blink;` is answered with `mode`. Rust readers write `?` at the end of an expression: the fix is `try` in front of it.
