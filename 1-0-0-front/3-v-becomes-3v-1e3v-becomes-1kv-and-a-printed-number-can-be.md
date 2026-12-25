+++
id = "01MAP55PEQPJPX1KKGCAMJ6FRB"
title = "`3[V]` becomes `3V`, `1e3V` becomes `1kV`, and a printed number can be pasted back"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP5505M3YX66THCNHZ7VADQ"
reporter = "logandapp"
created = "2026-12-25T08:30:40Z"
updated = "2026-12-25T08:30:40Z"
idempotency_key = "plan-1-0-F-135"
aliases = ["plan F-135"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-syntax/src/fmt.rs", "crates/regolith/regolith-syntax/tests/fmt.rs", "crates/regolith/regolith-units/src/table.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP51CVQ2CZPXRHFVAKBP36H"

[[acceptance]]
text = "The formatter rewrites a bracket round one simple unit and an exponent that a prefix can carry; `1e3` without a unit and `[N*m]` stay; the value of every rewritten literal is the same exact rational."
bound = false
+++

Part of: The formatter gives each file its one layout and never changes a word.

Rules: quartzite 2.3, 2.6.

Red test: regolith-syntax::fmt::a_quantity_is_written_with_its_prefix.

The prefix column of units.tsv says which symbols take a prefix. Messages print numbers with the same function.
