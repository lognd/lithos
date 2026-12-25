+++
id = "01MAP548RBFGBVGTZBSK9E9PBP"
title = "A limit switch, a broken switch wire or `stop` halts both drives within 5 ms"
type = "task"
category = "todo"
priority = "high"
points = 2
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:29:53Z"
updated = "2026-12-25T08:29:53Z"
idempotency_key = "plan-1-0-D-154"
aliases = ["plan D-154"]
labels = ["1.0", "area-d", "creates:examples/winder/**", "creates:crates/quartzite/qz/tests/three_programs.rs"]
scope = ["examples/winder/**", "crates/quartzite/qz/tests/three_programs.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53XQXSTYBC2570D6Q4Q50"

[[links]]
kind = "blocked-by"
target = "01MAP546C2111Z7S32CSHWCJ7W"

[[acceptance]]
text = "Each of the three stops both step outputs within 5 ms and switches the drivers off after the ramp or at once, as the table of the README says. A new start needs `start` again, and a pressed switch lets the guide move away from it only."
bound = false
+++

Part of: Three new programs run on three other processors.

Rules: quartzite 5.1.

Red test: qz::three_programs::each_stop_halts_both_drives.

Rulings: D-Q4 (docs/spec/quartzite/1.0/RULINGS.md).
