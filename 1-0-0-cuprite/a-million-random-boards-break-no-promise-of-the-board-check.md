+++
id = "01MAP55PRJ7Z9417FCNY53BGP4"
title = "A million random boards break no promise of the board check"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:40Z"
updated = "2026-12-25T08:30:40Z"
idempotency_key = "plan-1-0-U-060"
aliases = ["plan U-060"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/tests/random_boards.rs"]
scope = [".github/workflows/nightly.yml", "crates/cuprite/cuprite-board/tests/random_boards.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZQJNCRQTQ8FAANQQA7JE"

[[links]]
kind = "blocked-by"
target = "01MAP502Z38QWZXM5WNR2H0TG3"

[[links]]
kind = "blocked-by"
target = "01MAP53AJWP5C7KQG5P5KZT6KJ"

[[acceptance]]
text = "A generator writes boards with 2 to 8 parts; the reference program solves each at random values inside every range and in every settled state; no board that cup accepts with no open row breaks a limit; at least 30 percent of the boards are accepted; a failure prints its seed and runs alone."
bound = false
+++

Part of: Voltages, currents and supplies of a board are computed exactly and compared with the limits of its parts.

Rules: 1.0/00_scope.md X4.

Red test: cuprite-board::random_boards::no_accepted_board_breaks_a_limit.

Rulings: U-Q11 (docs/spec/quartzite/1.0/RULINGS.md).

Mutate: move one wire, change one value by a factor of ten, delete one part. The reference program reads the same .cup text, not the data of cup, or both share one mistake.
