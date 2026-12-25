+++
id = "01MAP4ZV4CHDYKMZ2EA3B62MY3"
title = "`cup export kicad` writes a netlist file with every part, pin and net of a board"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:28Z"
updated = "2026-12-25T08:27:28Z"
idempotency_key = "plan-1-0-U-151"
aliases = ["plan U-151"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/netlist_out.rs", "creates:crates/cuprite/cup/src/export.rs"]
scope = ["crates/cuprite/cuprite-interchange/src/lib.rs", "crates/cuprite/cuprite-interchange/src/uuid.rs", "crates/cuprite/cup/src/main.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-interchange/src/netlist_out.rs", "crates/cuprite/cup/src/export.rs"]

[[acceptance]]
text = "For esc_a derived/cuprite/esc_a@r1/kicad.net has one component for each part and one net for each net, supply and ground with the pad numbers of the part files; `tstamps` and the field `lithos.path` follow rule R6; read back with the parser of cuprite-interchange it gives the same pads on the same nets; two runs give the same bytes."
bound = false
+++

Part of: A board leaves cup as a netlist for KiCad and as a parts list for a shop.

Rules: 7.20 Export rules R1, R6, R8.

Red test: cup::cli::export_kicad_of_esc_a_reads_back_to_the_same_nets.

R5-8 compares this export of two boards and cannot start before it: do this one early. References: R1 without the lock (class letter, order of the source); U-152 keeps them. uuid.rs has the UUIDv5. No date and no host in the file.
