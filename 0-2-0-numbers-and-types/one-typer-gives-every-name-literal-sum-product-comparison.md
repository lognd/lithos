+++
id = "01MAP50JBR7G940Z1NRF6DCS66"
title = "One typer gives every name, literal, sum, product, comparison and test its range, step and kind"
type = "task"
category = "todo"
priority = "high"
points = 5
parent = "01MAP50HCDMMF7DDJH2P5WYPEB"
reporter = "logandapp"
created = "2026-12-25T08:27:52Z"
updated = "2026-12-25T08:27:52Z"
idempotency_key = "plan-1-0-N-012"
aliases = ["plan N-012"]
labels = ["1.0", "area-n", "creates:crates/quartzite/quartzite-front/src/typer/mod.rs", "creates:crates/quartzite/quartzite-front/tests/typer.rs"]
scope = ["crates/quartzite/quartzite-front/src/lib.rs", "crates/quartzite/quartzite-front/src/typer/mod.rs", "crates/quartzite/quartzite-front/tests/typer.rs"]

[[links]]
kind = "blocked-by"
target = "01MANRGQ66708KYTSVZK3WK6KS"

[[links]]
kind = "blocked-by"
target = "01MANRGQMB7BRCR30M9BKPM9EC"

[[links]]
kind = "blocked-by"
target = "01MAP50H3SQBRJJ06D6X7EW79C"

[[links]]
kind = "blocked-by"
target = "01MAP50HSMVKT38Q9Q848R6AEY"

[[links]]
kind = "blocked-by"
target = "01MAP50J2D133QBR9GFGHS7J18"

[[acceptance]]
text = "A table of 300 lines gives the range, step and kind or the code and its place, among them `0b101`, `-0.5`, `on == true`, `x in 3..=9` and `if a { b } else { c }` as a value; for operands of 4 bits its ranges equal a brute force over all values."
bound = false
+++

Part of: Every expression is read once, typed once and lowered once.

Rules: 3.1; 7.1; 8.1.

Red test: quartzite-front::typer::ranges_equal_brute_force.

Rulings: N-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

Take the rules from body.rs (`binary`, `store`) and fnbody.rs (`Dim`, bounds); fnbody.rs is the better half. Today `on == true` is R25301 and `0b101`, `in` and a value `if` are exit 3. New files beside the old readers: nothing is switched over yet.
