+++
id = "01MAP4Z548PNTQRRJM21HPR6CW"
title = "An image is written through a debug probe, read back and started"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:06Z"
updated = "2026-12-25T08:27:06Z"
idempotency_key = "plan-1-0-B-111"
aliases = ["plan B-111"]
labels = ["1.0", "area-b", "creates:crates/quartzite/qz/src/probe.rs", "creates:crates/quartzite/qz/tests/probe.rs"]
scope = ["crates/quartzite/qz/src/cli.rs", "crates/quartzite/qz/src/lib.rs", "docs/using_qz.md", "crates/lithos/lithos-io/src/lib.rs", "crates/quartzite/qz/src/probe.rs", "crates/quartzite/qz/tests/probe.rs"]

[[acceptance]]
text = "With a NUCLEO-G474RE on the USB `qz flash` in hello_blink writes the image, compares each byte, resets, prints name of the part, serial number of the probe and hash of the image and ends with exit 0 in under 10 s. A part that is not the one of the board is refused before the first write. CI runs it against a stand-in."
bound = false
+++

Part of: An image gets onto each of the four boards, and a connected part can be asked.

Rules: lithos 10.1.

Red test: qz::probe::the_image_is_written_read_back_and_started.

Rulings: B-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

Start `probe-rs` (MIT or Apache) as a process, never link it; read the help of its commands to list, write, verify and reset for the version that is pinned. Without the program: M00122 with the way to get it. D-048 sets `lithos flash` on top.
