+++
id = "01MAP52XWNEX8XQKMNJYBDQM7Q"
title = "Five phases follow from height and speed, and each has one way forward"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:09Z"
updated = "2026-12-25T08:29:09Z"
idempotency_key = "plan-1-0-D-132"
aliases = ["plan D-132"]
labels = ["1.0", "area-d", "creates:tools/flight_reference.py"]
scope = ["examples/apogee_fc/firmware/**", "tools/flight_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP52H292NJ0XD55PK2N18Z2"

[[links]]
kind = "blocked-by"
target = "01MAP52QGYXZHCWHJ0KMJ2JE05"

[[links]]
kind = "blocked-by"
target = "01MAP52RD3Z2S22DGFT9BNJFKW"

[[acceptance]]
text = "pad, boost, coast, descent, landed. On 200 computed flights (burn 0.5 s to 5 s, top 100 m to 3000 m) the top is found once and at most 0.5 s late. An hour on the pad in the wind or a dropped board fires nothing. After a reset in flight the program goes on in the phase it was in."
bound = false
+++

Part of: apogee_fc finds the top of its flight and fires each channel once.

Rules: quartzite 20.6.

Red test: examples/apogee_fc/firmware/tests/phases.qz.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

firmware/gaps/flight_machine.qz.gap is the first sketch. Launch: more than 3 g for 0.1 s and 10 m of height. No call of the top in the first second after burnout.
