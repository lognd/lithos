+++
id = "01MAP535SV2NNXRJ26ZYG949MG"
title = "Air temperature and humidity come over I2C, and a failing sensor costs readings, not the program"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:17Z"
updated = "2026-12-25T08:45:58Z"
idempotency_key = "plan-1-0-D-142"
aliases = ["plan D-142"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/grow_parts.rs"]
scope = ["examples/grow_node/firmware/**", "crates/quartzite/qz/tests/grow_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP524Y93M63B028NE55AA11"

[[links]]
kind = "blocked-by"
target = "01MAP52902PDVMASDG0YMVB7FG"

[[links]]
kind = "blocked-by"
target = "01MAP52RP5ZRKKPS0FAZV98GFN"

[[links]]
kind = "blocked-by"
target = "01MAP52WQ66K7MJZABFJ8HZH2B"

[[links]]
kind = "blocked-by"
target = "01MAP5WWPQAJ5TK8RR7NN0WE00"

[[links]]
kind = "blocked-by"
target = "01MAP5WX0JQQ6N2809REQHW4AA"

[[acceptance]]
text = "Every 2 s one measurement with its wait and its check byte. A missing sensor, a stuck line and a wrong check byte give none for this reading, the bus is freed again, and after five in a row the state says `air sensor lost`. The heater goes on meanwhile."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: quartzite 12.3, 23.

Red test: qz::grow_parts::a_stuck_bus_leaves_the_heater_running.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

SHT4x (address 0x44, check byte 0x31 with start value 0xFF) is cheap and also serves the page of the tutorial about a sensor.
