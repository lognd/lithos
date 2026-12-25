+++
id = "01MAP564TA6F2Z3F8EWHX5XKNK"
title = "A board object that is named like a kind of requirement is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:55Z"
updated = "2026-12-25T08:30:55Z"
idempotency_key = "plan-1-0-U-117"
aliases = ["plan U-117"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/names.rs", "conformance/cuprite/C53107_reserved_name/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "A sense chain, part, net, port or instance called `progress`, `hard_fault`, `phase_limit`, `duty_max`, `dead_time`, `drive_limit`, `part_temp`, `heartbeat`, `one_shot` or `loaded` is C53107 at the name and says which kind of object it is."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.3a line 215; 7.3 Reserved names.

Red test: conformance/cuprite/C53107_reserved_name.

Codes: C53107.

names.rs walks all names for C53126: add the list there. ROW_KINDS in board.rs has the words. The `allow` list of the case names two retired codes.
