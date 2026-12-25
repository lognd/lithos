+++
id = "01MAP565DPZJSGD37QNMYHA1S2"
title = "The largest example board is checked in under 0.2 seconds"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:55Z"
updated = "2026-12-25T08:30:55Z"
idempotency_key = "plan-1-0-U-119"
aliases = ["plan U-119"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cup/tests/speed.rs"]
scope = [".github/workflows/nightly.yml", "crates/cuprite/cup/tests/speed.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFZSMD1WVG6XHETGS0TC"

[[links]]
kind = "blocked-by"
target = "01MAP53FZS3K8QV5A36QKXG9AB"

[[acceptance]]
text = "`cup check` of grow_node and of esc_a takes under 0.2 s in a release build on the gated host, reading the part files and writing the netlist included; the number stands in the nightly log and a run above it fails."
bound = false
+++

Part of: A run of cup says everything it found, everything it could not decide, and why.

Rules: 1.0/00_scope.md X6.

Red test: cup::speed::the_largest_example_board_is_checked_in_200_ms.

X6 gives `lithos check` 2 s in all and 0.3 s after a change of one line. The solver of ~EZSQQGG (U-051) costs 2^n for n resistors in one group: the cap of 10 is there for this.
