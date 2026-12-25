+++
id = "01MAP516WS0JS22F1MRNKBM36Z"
title = "A declaration, cast, loop or type of C is answered with the quartzite line"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:13Z"
updated = "2026-12-25T08:28:13Z"
idempotency_key = "plan-1-0-F-073"
aliases = ["plan F-073"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv", "creates:crates/quartzite/qz/tests/first_mistakes/answers.txt"]
scope = ["crates/regolith/regolith-syntax/src/check.rs", "docs/spec/lithos/registry/spellings.tsv", "crates/quartzite/qz/tests/first_mistakes/answers.txt"]

[[links]]
kind = "blocked-by"
target = "01MAP4YTP0EZTCGCMJ4P806389"

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "`int x = 5;`, `bool on = false;`, `uint8_t x`, `u8 buf[4];`, `(u8)x`, `for (int i = 0; i < 8; i++)`, `switch (x)`, `do {`, `return 0;` in a task, `if (a = b)` and `TRUE` each give one message whose fix is the whole new line."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: quartzite 2.6; 3.1.

Red test: qz::first_mistakes::the_declarations_of_c_are_answered.

`<word> <word> =` at the start of a statement is the pattern of a C declaration; the type names int, long, float, double, char, unsigned, size_t and uintN_t are rows with the quartzite type beside them.
