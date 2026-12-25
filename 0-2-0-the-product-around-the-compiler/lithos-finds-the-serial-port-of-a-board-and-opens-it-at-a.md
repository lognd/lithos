+++
id = "01MAP50ZF4Y3CGVG4NAG07H522"
title = "lithos finds the serial port of a board and opens it at a given speed on all three systems"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:05Z"
updated = "2026-12-25T08:28:05Z"
idempotency_key = "plan-1-0-D-043"
aliases = ["plan D-043"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-serial/**"]
scope = ["Cargo.toml", "crates/lithos/lithos-serial/**"]

[[acceptance]]
text = "On Linux and macOS 100,000 bytes go both ways over a pair of pseudo terminals at 57600 without a loss. For Windows the call of `mode` and the reading of the port list are tested as text, and a person runs it once with an Uno. The crate has no unsafe code."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: lithos-serial::port::bytes_come_back_from_a_pseudo_terminal.

Rulings: D-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

`stty` or `mode com5: baud=57600 to=off dtr=on`, then open the port as a file; on Windows with share_mode(0). Settings of `mode` survive the next opening (Microsoft, devio). Read in a thread of its own, so that a wait can end.
