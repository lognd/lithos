+++
id = "01MAP5541QSHVP3BGNHP1TVH2H"
title = "The format of the netlist is frozen, and thirteen boards have golden files"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:21Z"
updated = "2026-12-25T08:30:21Z"
idempotency_key = "plan-1-0-U-134"
aliases = ["plan U-134"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/tests/golden_netlists.rs"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "docs/spec/cuprite/7_17_carries.md", "crates/cuprite/cuprite-board/tests/golden_netlists.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z5D5NAPJ970VJB2HQAKT"

[[links]]
kind = "blocked-by"
target = "01MAP4ZWSVVZQ69R56M64F35PX"

[[links]]
kind = "blocked-by"
target = "01MAP50X2R4PTY3B9600NG936X"

[[links]]
kind = "blocked-by"
target = "01MAP511CY76NHM7XNWVZPQ424"

[[links]]
kind = "blocked-by"
target = "01MAP52FWESNJY128SCY4YAXT1"

[[links]]
kind = "blocked-by"
target = "01MAP53XQXSTYBC2570D6Q4Q50"

[[links]]
kind = "blocked-by"
target = "01MAP547VYNMNGDJ4A936N5Y9E"

[[links]]
kind = "blocked-by"
target = "01MAP54B95KYN1JY160Z20G43G"

[[acceptance]]
text = "`BoardNetlist@1` is listed field by field in one table with the reader of each field; the netlists of the 13 boards stand as golden files; two runs and two hosts give the same bytes; a field that no reader uses is gone."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: 7.17; lithos 4.8.

Red test: cuprite-board::golden_netlists::the_netlists_of_all_thirteen_boards_are_unchanged.

The test in tests/netlist.rs compares the fields that quartzite reads with an authored fixture: extend it to the table. The hash of the source text makes a golden file change with each comment: keep it apart.
