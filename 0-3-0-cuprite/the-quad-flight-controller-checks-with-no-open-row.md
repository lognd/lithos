+++
id = "01MAP53C1R606E39R7CJS15GAF"
title = "The quad flight controller checks with no open row"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:24Z"
updated = "2026-12-25T08:29:24Z"
idempotency_key = "plan-1-0-U-215"
aliases = ["plan U-215"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/quad_fc/board/quad_fc.cup", "examples/quad_fc/pkgs/lib.fc/facets.cupp", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3QGNWN3597CJ7FNTQG9"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[links]]
kind = "blocked-by"
target = "01MAP530F41YST6F0S2KF9RCV3"

[[acceptance]]
text = "The 3.3 V regulator gives more than the 157 mA its parts can take; the receiver, GPS and telemetry connectors state what their 5 V pins may take; the current-sense input has a port with a voltage range; the buzzer has a current; `cup check` prints `open: 0`."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: 1.0/00_scope.md X2.

Red test: cup::examples::the_quad_board_has_no_open_row.

Its own line `require budget_v3v3` is false today: 150.4 mA for the chips alone, 157 mA with pulls and LEDs, from a 150 mA regulator, and no tool says so.
