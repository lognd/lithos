+++
id = "01MAP5X2MAYJTRPTMQTHJW0PNG"
title = "The ready pin of a part starts the task that reads it"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:26Z"
updated = "2026-12-25T08:43:26Z"
idempotency_key = "plan-1-0-H-177"
aliases = ["plan H-177"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-mid/src/graph/mod.rs", "crates/quartzite/quartzite-mid/tests/graph.rs", "crates/quartzite/quartzite-front/src/items/task.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP52GFEVV4H8TNSGG7FSGXV"

[[links]]
kind = "blocked-by"
target = "01MAP5WV3Q49RYJZW7VTGEEW8B"

[[links]]
kind = "blocked-by"
target = "01MAP5WZF7N94Y8FTP7Z7SVEDT"

[[acceptance]]
text = "`board.imu_int.rising -> run rate_loop(gyro, pwm) deadline 500us budget 200us;` builds without `every >=`, because the file of the part states its greatest rate; the row of the task has the period 1/rate; the same arrow on a pin without such a fact is Q34712."
bound = false
+++

Part of: Sensors and memories on SPI and I2C are read through their own part file.

Rules: 22.3; C-Q5.

Red test: quartzite-mid::graph::a_ready_pin_brings_its_rate.

Rulings: H-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

A written spacing is kept by a mask that the tick opens again: at 1 kHz on a tick of 1 kHz it drops each second edge. So sensors state their rate. Take its upper end: the oscillator of such a part is up to 10 percent fast.
