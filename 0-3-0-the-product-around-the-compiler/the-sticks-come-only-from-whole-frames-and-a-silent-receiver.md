+++
id = "01MAP52XA5KGZ05V3VM668TKSG"
title = "The sticks come only from whole frames, and a silent receiver is noticed after 100 ms"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:09Z"
updated = "2026-12-25T08:29:09Z"
idempotency_key = "plan-1-0-D-124"
aliases = ["plan D-124"]
labels = ["1.0", "area-d", "creates:tools/quad_reference.py"]
scope = ["examples/quad_fc/firmware/**", "tools/quad_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP52JJVJACV0AJNX9NZMVDV"

[[links]]
kind = "blocked-by"
target = "01MAP52Q7Q2KRPAV1QTYHGR82X"

[[links]]
kind = "blocked-by"
target = "01MAP52RP5ZRKKPS0FAZV98GFN"

[[links]]
kind = "blocked-by"
target = "01MAP52SHKQC2F9JZHX90ASC2N"

[[acceptance]]
text = "A stored stream of 1000 frames with flipped bits, cut frames and shifted starts gives the sticks of each whole frame and of no broken one, and counts the broken ones. 100 ms after the last whole frame `sticks.get()` gives none."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 19.1, 21.5.

Red test: examples/quad_fc/firmware/tests/receiver.qz.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

CRSF: 420000 baud, 8N1, address, length, type, payload, check byte with polynomial 0xD5. The worker reads the protocol text of the receiver maker. SBUS is out: it is inverted, and no claim can invert.
