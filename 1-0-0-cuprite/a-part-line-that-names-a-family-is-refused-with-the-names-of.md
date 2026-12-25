+++
id = "01MAP56479RB8XHY0JC9JD3R2Y"
title = "A part line that names a family is refused with the names of its variants"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:54Z"
updated = "2026-12-25T08:30:54Z"
idempotency_key = "plan-1-0-U-018"
aliases = ["plan U-018"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "conformance/cuprite/C53704_family_variant_unresolved/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "`part drv: drv8323;` is C53704 at the name and lists drv8323rs and drv8323rh, the variants its package holds; `part drv: drv8323rs;` passes; a name that begins no part file of the package stays R20201."
bound = false
+++

Part of: cup reads every number of a part file and of a board that one of its rules needs.

Rules: 7.3 parts; 7.18.

Red test: conformance/cuprite/C53704_family_variant_unresolved.

Codes: C53704.

Start at `find` (netlist.rs:75), which also takes the first of two part files with one name in silence: refuse that too. The case lists four variants, the fixture has two, and its `allow` names two retired codes.
