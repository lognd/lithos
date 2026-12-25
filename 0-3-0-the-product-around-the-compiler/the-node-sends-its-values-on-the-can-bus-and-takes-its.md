+++
id = "01MAP53064QYGD28TGG1B146A8"
title = "The node sends its values on the CAN bus and takes its targets from it"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:12Z"
updated = "2026-12-25T08:45:57Z"
idempotency_key = "plan-1-0-D-144"
aliases = ["plan D-144"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/grow_parts.rs"]
scope = ["examples/grow_node/firmware/**", "crates/quartzite/qz/tests/grow_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52SV69PH9CW67WZRZBNJB"

[[links]]
kind = "blocked-by"
target = "01MAP52V9FSAFPD1TAMWF8M7V6"

[[links]]
kind = "blocked-by"
target = "01MAP5X30TCHHRSANY2CCMK6P1"

[[links]]
kind = "blocked-by"
target = "01MAP5X4JKWE9VQ1VB11YDST0Z"

[[acceptance]]
text = "Each second one frame with temperature, humidity and state. A frame with the id of the targets sets them when they are in range. With the bus unplugged for 10 s the heater goes on, and the frames come again when it is back."
bound = false
+++

Part of: grow_node heats, measures, answers on two buses and sleeps in between.

Rules: quartzite 5.1a.

Red test: qz::grow_parts::the_node_comes_back_after_an_unplugged_bus.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The only program with CAN: 1.0/00_scope.md section 5 names CAN for the G474.
