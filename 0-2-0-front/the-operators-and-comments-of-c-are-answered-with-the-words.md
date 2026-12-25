+++
id = "01MAP51A9XMXT12X5T4QWZ8HBN"
title = "The operators and comments of C are answered with the words and signs of quartzite"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50MPGH63RHD98ZD5T1BZJ"
reporter = "logandapp"
created = "2026-12-25T08:28:16Z"
updated = "2026-12-25T08:28:16Z"
idempotency_key = "plan-1-0-F-072"
aliases = ["plan F-072"]
labels = ["1.0", "area-f", "creates:docs/spec/lithos/registry/spellings.tsv", "creates:crates/quartzite/qz/tests/first_mistakes/answers.txt"]
scope = ["crates/regolith/regolith-syntax/src/lexer.rs", "crates/regolith/regolith-syntax/src/check.rs", "docs/spec/lithos/registry/spellings.tsv", "crates/quartzite/qz/tests/first_mistakes/answers.txt"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZTABTMDFJPGTBV9K0DTG"

[[links]]
kind = "blocked-by"
target = "01MAP5100PMR45MPC8EPZ4M3ZM"

[[acceptance]]
text = "`&&`, `||`, `!x`, `n++`, `n--`, `p->f`, `a ? b : c`, `x == true`, `/* */`, `#` before a word, `#include`, `#define` and `std::` each give one message at the sign, with the line to write; `a != b` and `e -> run t()` stay accepted."
bound = false
+++

Part of: A habit from C, C++, Arduino, Rust or Python is answered with the quartzite form.

Rules: quartzite 2.0 rules 9, 10; 2.1.

Red test: qz::first_mistakes::the_signs_of_c_are_answered.

`&&` is R10207 today (`&` has a blank before it only); `/* */` and `#` in front of the `use` line hide it: `a program of 0 use lines`.
