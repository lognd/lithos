+++
id = "01MAP51ZEZAR3GT3EWTJBDA0MV"
title = "A function may branch, return early and end in a value"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51VGNRW3F8A5T6GH75QWH"
reporter = "logandapp"
created = "2026-12-25T08:28:38Z"
updated = "2026-12-25T08:28:38Z"
idempotency_key = "plan-1-0-E-012"
aliases = ["plan E-012"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-front/src/items/**", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-front/tests/fn_numerics.rs", "crates/quartzite/quartzite-mid/src/body/**", "crates/quartzite/quartzite-mid/tests/fnlower.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50NCRFSMW2MXVNCD82JSF"

[[links]]
kind = "blocked-by"
target = "01MAP50NNNFC3R0T9RJKBT9SK5"

[[acceptance]]
text = "`fn f(raw: u8) -> u8 { if raw == 0 { return 1; } raw }` gives the values of its table in the interpreter and on the emulator; `fn g(a: u8) -> u8 { let b = a; }` is refused at its closing brace; `fn h(a: u8) -> u8;` without a body passes `qz check`, and `qz build` refuses its call."
bound = false
+++

Part of: A function has branches, loops, calls and handles, and a call is what the header says.

Rules: 15.1; lithos 3.2.

Red test: quartzite-mid::fnlower::a_function_with_an_early_return_gives_its_table.

Rulings: E-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

fnbody.rs reads only `let` and `return`. An `if` whose arms both end in a value is a value. 345 of 507 functions under conformance/quartzite end in a bare value (lithos 3.2, Semicolons). A function names no `shared` and no `static`: Q34018.
