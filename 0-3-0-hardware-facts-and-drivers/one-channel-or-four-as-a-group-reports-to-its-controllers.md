+++
id = "01MAP5X29SP1A2K4TRFT62H81J"
title = "One channel, or four as a group, reports to its controllers that it is at its limit"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5WS19BT9G3QBPFK1WM1A9"
reporter = "logandapp"
created = "2026-12-25T08:43:26Z"
updated = "2026-12-25T08:43:26Z"
idempotency_key = "plan-1-0-H-134"
aliases = ["plan H-134"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-front/src/items/duty.rs", "crates/quartzite/quartzite-mid/src/pwm.rs", "crates/quartzite/quartzite-mid/src/body/duty.rs", "crates/quartzite/quartzite-front/tests/pwm.rs", "crates/quartzite/quartzite-mid/tests/duty3.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5201SDDB0S9N2S3VXJA8M"

[[links]]
kind = "blocked-by"
target = "01MAP5WPK7K5GR1J14G6KRF415"

[[acceptance]]
text = "`std.pwm4(m1, m2, m3, m4, max: 95%)` writes four duties in one group at the update of tim1, and `pwm.sat` tells the controllers that one of the four was held; `tim1.ch(2).pwm(out: board.heat_gate, max: 100%)` gives `heat.sat` for one channel; writing one channel of the group alone is Q33601; pwm3 keeps its bytes."
bound = false
+++

Part of: Timers give duties, steps and counts, with numbers that the other checks can read.

Rules: 5.1a; 34 Saturating.

Red test: quartzite-mid::duty3::four_duties_land_at_one_update.

std.pwm3 is the only group today and a single channel has no limit report (decision N14-L342 has it). Make the group a list of 1 to 4 channels, one code path. For ~JBDY7D0 (D-125) (four motors) and ~ZRZBNJB (D-141) (heater). Compare values only, no new registers.
