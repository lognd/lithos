+++
id = "01MAP559GJP0K7MT3P569DE1JP"
title = "Time, stack and memory of C code enter the sums, and each row that reads them is assumed"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:27Z"
updated = "2026-12-25T08:30:27Z"
idempotency_key = "plan-1-0-V-127"
aliases = ["plan V-127"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/extern_c.rs"]
scope = ["crates/quartzite/qz/src/source.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/extern_c.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZXY1PGR16QVT01D40HSR"

[[links]]
kind = "blocked-by"
target = "01MAP4ZY752FPP575GXDZV0075"

[[links]]
kind = "blocked-by"
target = "01MAP552GJ6QXVQ5ZEGXASHJCP"

[[acceptance]]
text = "Stack bound and response time of the calling context contain the written numbers. The report lists object file, sha256, function, stack and time under ASSUMED, and each row that rests on them names the function."
bound = false
+++

Part of: C code of a vendor is linked under a written contract.

Rules: 41.10a; 27.4.

Red test: qz::extern_c::a_row_with_a_number_of_c_is_assumed.

Rulings: V-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

The written numbers have the kind `written` of the evidence core, so nothing new is needed in the join. The bench step for measured times checks them on the part.
