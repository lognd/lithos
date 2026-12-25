+++
id = "01MAP5393Q5JYHFVXWZ00F5XX7"
title = "The apogee flight computer checks with no open row"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:29:21Z"
updated = "2026-12-25T08:29:21Z"
idempotency_key = "plan-1-0-U-216"
aliases = ["plan U-216"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["examples/apogee_fc/**", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z6RQ24ZKJWA6948V18ET"

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[links]]
kind = "blocked-by"
target = "01MAP530F41YST6F0S2KF9RCV3"

[[links]]
kind = "blocked-by"
target = "01MAP531B1NFKRTVS0M4SHR964"

[[acceptance]]
text = "The selects of its three SPI parts have pull-ups; the battery port gives what an igniter takes (up to 4.4 A) and the servo connector states its current; both firing channels stay off in every settled state; its processor has the pins pc0 and pc1 that the board uses; `cup check` prints `open: 0`."
bound = false
+++

Part of: The ten example boards are boards one could build, and none has an open row.

Rules: 7.3 std.one_shot; 1.0/00_scope.md X2.

Red test: cup::examples::the_apogee_board_has_no_open_row.

The 48 pad package has no pc0 and pc1: take the LQFP64. Two SPI parts share spi1_miso and nothing holds their selects before the program runs, so both may answer at once. The cases of C53816 must pass unchanged.
