+++
id = "01MAP564GRMEKS4DQZ5C7D0ZCB"
title = "A USB-C input whose two CC pins share one pull-down is refused"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:54Z"
updated = "2026-12-25T08:30:54Z"
idempotency_key = "plan-1-0-U-073"
aliases = ["plan U-073"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/rows.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "conformance/cuprite/C53101_usbc_cc_shared/**", "crates/cuprite/cuprite-board/tests/corpus.rs"]

[[acceptance]]
text = "`net cc: analog { usb.cc1, usb.cc2, r_rd.p1 }` is C53101 at the net with the port and the resistor; one 5.1 kohm resistor for each CC pin passes."
bound = false
+++

Part of: The buses and sensors of a board fit each other and the program.

Rules: 7.6 A USB-C sink.

Red test: conformance/cuprite/C53101_usbc_cc_shared.

Codes: C53101.

The rule reads the roles cc1 and cc2 of a `Usb.C.sink` port and needs no number. No reference board has such a socket: it is here for the habit (one point).
