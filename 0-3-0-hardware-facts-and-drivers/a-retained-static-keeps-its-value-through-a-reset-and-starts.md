+++
id = "01MAP5X48FGYA3D090P1BE01N8"
title = "A `retained` static keeps its value through a reset and starts anew after a loss of power"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:28Z"
updated = "2026-12-25T08:43:28Z"
idempotency_key = "plan-1-0-H-258"
aliases = ["plan H-258"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/decl.rs", "crates/quartzite/quartzite-front/src/types.rs", "crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/shared.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZS7QMX0HZVM4TBS7FBZG"

[[acceptance]]
text = "`retained flights: u32 = 0;` keeps its value over a watchdog, software and pin reset and is 0 after a loss of power: a check word beside it is written in the same masked piece, and a start that finds a wrong one takes the start value; an image with another layout starts anew; the report lists each with this sentence."
bound = false
+++

Part of: What a program keeps outlives a reset or a power cut, and no function calls itself.

Rules: 24.1a; 25.2.

Red test: quartzite-mid::runtime::a_retained_static_with_a_wrong_check_word_starts_anew.

For ~YBDQM7Q (D-132) (the phase of a flight). RAM after power-up is random, so the value alone says nothing; the check word covers value, name and type. A reset between the two stores loses the value: write the check word of the new value last and say it.
