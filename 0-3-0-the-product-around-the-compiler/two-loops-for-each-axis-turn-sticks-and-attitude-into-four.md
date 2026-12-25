+++
id = "01MAP52XKCFH6211B1GJBDY7D0"
title = "Two loops for each axis turn sticks and attitude into four motor commands"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:09Z"
updated = "2026-12-25T08:45:56Z"
idempotency_key = "plan-1-0-D-125"
aliases = ["plan D-125"]
labels = ["1.0", "area-d"]
scope = ["examples/quad_fc/firmware/**"]

[[links]]
kind = "blocked-by"
target = "01MAP52QTVGDSCEN0VD1SSGJ70"

[[links]]
kind = "blocked-by"
target = "01MAP52R3WNQPW4XYCPNA8GG0K"

[[links]]
kind = "blocked-by"
target = "01MAP52T4HW0V8RVQNW45X4V9H"

[[links]]
kind = "blocked-by"
target = "01MAP5X29SP1A2K4TRFT62H81J"

[[acceptance]]
text = "An angle loop gives a rate, a rate loop with a D term gives a share of thrust, a mixer gives each motor its command. A table has 200 inputs with the four outputs. When one motor would leave its range the yaw share gives way first, and the integrators of a limited axis hold."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 34.5; lithos 4.12.

Red test: examples/quad_fc/firmware/tests/mixer.qz.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

std.pwm3 is the only group today, so motor 4 stands outside and its limit is not seen by the controllers. The command of an ESC is a pulse of 1000 to 2000 us at 400 Hz.
