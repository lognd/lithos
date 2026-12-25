+++
id = "01MAP5653T5FKZ5BAX29K7TRS3"
title = "A board whose layout file is missing or unreadable has an open row that says so"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:55Z"
updated = "2026-12-25T08:30:55Z"
idempotency_key = "plan-1-0-U-118"
aliases = ["plan U-118"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "conformance/cuprite/C53602*/**", "docs/spec/CODES.md"]

[[acceptance]]
text = '`layout: kicad_pcb("b.kicad_pcb")` with no such file is an open row with C53602 and the path, and blocks a release; today it is a note and nothing else; a file of an unknown KiCad version stays C53605; `layout: none source ".."` is printed in the report.'
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.20 Release.

Red test: conformance/cuprite/C53602_layout_unchecked.

Codes: C53602.

Rulings: U-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

compare_layout (check.rs). Both cases must be written anew: the first is about design rules (1.x), and in __no_layout_line the refused and the accepted board are the same bytes, since C53110 took over its rule.
