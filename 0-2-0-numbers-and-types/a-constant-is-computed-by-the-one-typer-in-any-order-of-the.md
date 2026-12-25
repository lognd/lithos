+++
id = "01MAP50VP1GYH49NHSGD1ZK3VT"
title = "A constant is computed by the one typer, in any order of the file and in any number type"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:28:02Z"
updated = "2026-12-25T08:28:02Z"
idempotency_key = "plan-1-0-N-017"
aliases = ["plan N-017"]
labels = ["1.0", "area-n"]
scope = ["crates/quartzite/quartzite-front/src/items/constval.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/tests/const_range.rs", "crates/quartzite/qz/tests/fn_cases_full.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50KK0K3J0B8BSZ7Z0YMNP"

[[acceptance]]
text = "`const b: i32 = a * 2;` above `const a = 5;`, `const h: fixed<i16, frac: 11> = 0.5;`, `const n: u32 = 1_000_000;`, `const m: u16 = min(3, 5);` and `const off: bool = not true;` are read and used in a task with their exact values; the cases of Q25102 and Q25103 move from PENDING to RUN."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 2.3.

Red test: quartzite-front::const_range::constants_in_any_order.

Today `0.5` is R25313 and the other uses are R20201. constval.rs returns `None` for unknown forms and the item stays silently deferred. A constant that depends on itself has no code (N-Q5).
