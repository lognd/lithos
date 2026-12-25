+++
id = "01MAP52JJVJACV0AJNX9NZMVDV"
title = "quad_fc calculates in degrees, turns a second and shares of thrust"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:28:58Z"
updated = "2026-12-25T08:28:58Z"
idempotency_key = "plan-1-0-D-121"
aliases = ["plan D-121"]
labels = ["1.0", "area-d"]
scope = ["examples/quad_fc/firmware/**", "crates/quartzite/qz/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50VD04SK04E6MHEH91A6K"

[[links]]
kind = "blocked-by"
target = "01MAP526EQ1C4XYWKPPJDK31V0"

[[links]]
kind = "blocked-by"
target = "01MAP52F612B3NGV75112FA3G7"

[[acceptance]]
text = "No `A` and no `V` stands for an angle or a thrust in the program. Angles, rates and accelerations have their units, the outputs of the controllers are shares of the full thrust, and the battery is compared in volts at the battery. A rate given for an angle is R25301."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 7.1.

Red test: qz::examples::quad_fc_has_no_stand_in_units.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Today roll and pitch are `A<fixed<i16, 11>>` and are fed to the gains of the motor current. Units first: every later ticket of this program builds on them.
