+++
id = "01MAP514Y9MT669D3AXMJY3BTQ"
title = "Registers and memory of a connected part are read while it is halted and while it runs"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50JX8NDF89T86HA0VQRFW"
reporter = "logandapp"
created = "2026-12-25T08:28:11Z"
updated = "2026-12-25T08:28:11Z"
idempotency_key = "plan-1-0-B-112"
aliases = ["plan B-112"]
labels = ["1.0", "area-b", "creates:crates/quartzite/qz/src/probe.rs", "creates:crates/quartzite/qz/tests/probe.rs"]
scope = ["crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/src/probe.rs", "crates/quartzite/qz/tests/probe.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[acceptance]]
text = "`halt`, `run`, `read` and `core_registers` work on a NUCLEO-G474RE and on a Raspberry Pi Pico: after a halt the program counter lies in the image and the watchdog does not bite; a word of RAM is read each 100 ms while the LED goes on blinking. CI replays a recorded dialogue."
bound = false
+++

Part of: An image gets onto each of the four boards, and a connected part can be asked.

Rules: 28.4; lithos 10.1.

Red test: qz::probe::a_recorded_dialogue_gives_its_values.

Rulings: B-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

V-103, V-105 and V-108 use it. Memory: the read command of the probe program. Halt and core registers: about ten packets of the remote protocol of gdb with its server. Try first whether it reads memory of a core that runs.
