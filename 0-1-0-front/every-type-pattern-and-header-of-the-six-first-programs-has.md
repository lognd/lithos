+++
id = "01MAP4YTDEV1A0WPWTZVSKJ50K"
title = "Every type, pattern and header of the six first programs has a tree"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:26:55Z"
updated = "2026-12-25T08:26:55Z"
idempotency_key = "plan-1-0-F-014"
aliases = ["plan F-014"]
labels = ["1.0", "area-f", "creates:crates/regolith/regolith-syntax/src/tree.rs", "creates:crates/regolith/regolith-syntax/tests/tree.rs"]
scope = ["crates/regolith/regolith-syntax/src/states.rs", "crates/regolith/regolith-syntax/src/tree.rs", "crates/regolith/regolith-syntax/tests/tree.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YSW8F8FQK3V2GWPGS3X6"

[[acceptance]]
text = "`static pressed: bool debounce(20ms) = false;`, `let (tx, rx) = uart.split();`, `out: Usart<Tx>`, `v: &mut Valve[Closed -> Open]`, `[]?u8` and `u8!(Timeout | Crc)` print as committed trees; `u8[64]` and `u8!A | B` keep their codes and places."
bound = false
+++

Part of: The files of the six first programs are read by one parser, and a wrong form is refused where it stands.

Rules: quartzite 2.6, 19, 23.1; grammar X9.

Red test: regolith-syntax::tree::types_and_patterns_print_as_committed.

`let (tx, rx)` is where hello stops today (its gaps file). Types are read three times now: items/decl.rs, outcome.rs, items/stateform.rs.
