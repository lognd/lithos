+++
id = "01MAP55XMDWKV5W7D6TTH51AE0"
title = "No release is made from a board with an open row that no waiver names"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:47Z"
updated = "2026-12-25T08:30:47Z"
idempotency_key = "plan-1-0-U-115"
aliases = ["plan U-115"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cup/src/erc_report.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP50430MA5Q9W61VZ8NMKZE"

[[links]]
kind = "blocked-by"
target = "01MAP5180PDRGW5V63R8CYHRMX"

[[acceptance]]
text = "`lithos build --release` of a board with one open row is refused and prints the row; with a waiver for it the release is made and its report lists the waiver with reason and date; the report carries the fixed sentence about what the board check does not claim."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 7.20 Release; lithos 13.

Red test: cup::cli::the_board_report_of_an_open_row_blocks_a_release.

Rulings: U-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

The report is the JSON of ~78E9SXJ (U-112), written beside the netlist. `--deny-unchecked` stays as the same gate for CI without a release.
