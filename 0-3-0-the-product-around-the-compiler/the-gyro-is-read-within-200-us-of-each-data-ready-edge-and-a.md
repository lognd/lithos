+++
id = "01MAP52QTVGDSCEN0VD1SSGJ70"
title = "The gyro is read within 200 us of each data-ready edge, and a silent one ends the flight"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:29:03Z"
updated = "2026-12-25T08:45:53Z"
idempotency_key = "plan-1-0-D-122"
aliases = ["plan D-122"]
labels = ["1.0", "area-d", "creates:crates/quartzite/qz/tests/quad_parts.rs"]
scope = ["examples/quad_fc/firmware/**", "crates/quartzite/qz/tests/quad_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5270KARRM0X0HG9N0AEV2"

[[links]]
kind = "blocked-by"
target = "01MAP52902PDVMASDG0YMVB7FG"

[[links]]
kind = "blocked-by"
target = "01MAP52ADYK19Q9VB2BZJTSSR6"

[[links]]
kind = "blocked-by"
target = "01MAP52B3DEESXGRKWX02Y199R"

[[links]]
kind = "blocked-by"
target = "01MAP52GFEVV4H8TNSGG7FSGXV"

[[links]]
kind = "blocked-by"
target = "01MAP52JJVJACV0AJNX9NZMVDV"

[[links]]
kind = "blocked-by"
target = "01MAP52MY4AS218N2F5MQ76SWH"

[[links]]
kind = "blocked-by"
target = "01MAP5X0D1GXD63QNE19NW8KWX"

[[links]]
kind = "blocked-by"
target = "01MAP5X2MAYJTRPTMQTHJW0PNG"

[[acceptance]]
text = "An edge on imu_int starts one burst over SPI. Rates and accelerations reach the rate loop with the signs of a table of six positions of the board. A failed burst, or 5 ms without an edge, leads to `failsafe` and never to an old value."
bound = false
+++

Part of: quad_fc goes from its gyro to its four motors and stops them when it should.

Rules: quartzite 12.3, 22.1.

Red test: qz::quad_parts::six_positions_give_the_signs_of_the_table.

Rulings: D-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

At 1 kHz the edges come every millisecond: a masked line would lose every second one (area C, on arrows of a part).
