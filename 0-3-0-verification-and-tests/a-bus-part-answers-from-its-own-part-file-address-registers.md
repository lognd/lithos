+++
id = "01MAP52902PDVMASDG0YMVB7FG"
title = "A bus part answers from its own part file: address, registers, identity and times"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:28:48Z"
updated = "2026-12-25T08:45:47Z"
idempotency_key = "plan-1-0-V-036"
aliases = ["plan V-036"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/bus_part.rs", "creates:crates/quartzite/quartzite-world/tests/bus_part.rs"]
scope = ["crates/quartzite/quartzite-world/src/bus_part.rs", "crates/quartzite/quartzite-world/tests/bus_part.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP524Y93M63B028NE55AA11"

[[links]]
kind = "blocked-by"
target = "01MAP5WV3Q49RYJZW7VTGEEW8B"

[[links]]
kind = "blocked-by"
target = "01MAP5WX0JQQ6N2809REQHW4AA"

[[acceptance]]
text = "The barometer of quad_fc answers at 0x76 with the identity and reset values of its file, sets data-ready after its conversion time and NACKs another address. An access that the file does not describe ends the test with the register named."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: 12.3; 16.1.

Red test: quartzite-world::bus_part::a_part_answers_from_its_file.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

One engine for all parts with registers, no Rust code for each part. An EEPROM is the same engine with page size, write time and NACK while busy. The conversion row of the file is used backwards: from the quantity to raw counts.
