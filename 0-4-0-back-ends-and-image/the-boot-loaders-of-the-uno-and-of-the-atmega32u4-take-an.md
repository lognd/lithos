+++
id = "01MAP54D5B8TQ3VG57K6208KNX"
title = "The boot loaders of the Uno and of the ATmega32U4 take an image page by page and give it back"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:58Z"
updated = "2026-12-25T08:29:58Z"
idempotency_key = "plan-1-0-B-113"
aliases = ["plan B-113"]
labels = ["1.0", "area-b", "creates:crates/quartzite/qz/src/loader.rs", "creates:crates/quartzite/qz/tests/loader.rs"]
scope = ["crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/src/loader.rs", "crates/quartzite/qz/tests/loader.rs"]

[[acceptance]]
text = "Over a stream of bytes an image of 6 KB goes to a scripted loader of each kind in pages of 128 bytes and is read back; a wrong byte, a silent loader and the signature of another part each end with their own answer. An image that reaches into the loader is refused before the first page."
bound = false
+++

Part of: An image gets onto each of the four boards, and a connected part can be asked.

Rules: lithos 10.1.

Red test: qz::loader::an_image_goes_page_by_page_and_comes_back.

Rulings: B-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

STK500 version 1 (Atmel AVR061) for the Uno, AVR109 for the ATmega32U4: about ten commands each over a serial port that the system gives, no USB of our own. Size of the loader: 512 bytes and 4 KB, read it in the board file. D-045 opens the port.
