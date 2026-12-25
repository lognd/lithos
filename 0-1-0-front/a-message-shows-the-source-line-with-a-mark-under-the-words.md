+++
id = "01MAP505FTBR52RAMXVNADGVED"
title = "A message shows the source line with a mark under the words it speaks of"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YSFAP3YAZZSAGBQY12VH"
reporter = "logandapp"
created = "2026-12-25T08:27:39Z"
updated = "2026-12-25T08:27:39Z"
idempotency_key = "plan-1-0-F-053"
aliases = ["plan F-053"]
labels = ["1.0", "area-f"]
scope = ["crates/regolith/regolith-diag/src/render.rs", "crates/regolith/regolith-diag/tests/render.rs", "crates/quartzite/qz/src/report.rs", "crates/cuprite/cup/src", "docs/spec/lithos/10_tools/10_1_lithos_cli.md", "docs/spec/lithos/13_compiler/13_11_diagnostics.md"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZWGKGFE6REDFCFWEANM2"

[[acceptance]]
text = "For `led.sett(on);` the text holds the line number, the line as written and `^^^^` under `sett`. A TAB, a letter of two bytes, a span over two lines and an empty span at the end of a line put the mark in the right place. JSON is unchanged, `cup` prints the same form, and lithos 10.1 shows it."
bound = false
+++

Part of: Every message speaks of this program, shows the line and says what to write.

Rules: lithos 10.1 (text form).

Red test: regolith-diag::render::the_mark_stands_under_the_span.

Rulings: F-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

`render_text` has no source text: pass a function from a file name to its text. Spans carry an end already.
