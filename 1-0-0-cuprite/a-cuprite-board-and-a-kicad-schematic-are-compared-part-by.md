+++
id = "01MAP55R0HXKWC65GMJDD5K329"
title = "A cuprite board and a KiCad schematic are compared part by part and net by net"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:42Z"
updated = "2026-12-25T08:30:42Z"
idempotency_key = "plan-1-0-U-177"
aliases = ["plan U-177"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/compare_netlist.rs"]
scope = ["crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-interchange/src/compare_netlist.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54WAEJJ38YW11WAAQQYP3"

[[links]]
kind = "blocked-by"
target = "01MAP557Q2N21SC4H4S00JA1SW"

[[acceptance]]
text = "`cup check <board> --compare kicad:board.net` lists a missing part, another value, a pin on another net and a net split in two, each once with both places, and gives exit 1; equal up to the names of nets is exit 0; parts match by `lithos.path`, else by reference."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.20 Paths (verify-only).

Red test: cup::cli::compare_kicad_names_one_moved_wire.

Rulings: U-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

Compare the partition of the pads, not the names: one moved wire must give one line, not two broken nets. The layout comparison (kicad.rs, connectivity) does the same for a board file.
