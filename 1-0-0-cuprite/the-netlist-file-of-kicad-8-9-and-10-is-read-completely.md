+++
id = "01MAP54PC3VFZ8713W99YVS6DC"
title = "The netlist file of KiCad 8, 9 and 10 is read completely"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:07Z"
updated = "2026-12-25T08:30:07Z"
idempotency_key = "plan-1-0-U-171"
aliases = ["plan U-171"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/netlist_in.rs", "creates:crates/cuprite/cuprite-interchange/tests/netlist_in.rs"]
scope = ["crates/cuprite/cuprite-interchange/src/sexpr.rs", "crates/cuprite/cuprite-interchange/src/netlist_in.rs", "crates/cuprite/cuprite-interchange/tests/netlist_in.rs"]

[[acceptance]]
text = "Components with value, footprint, fields and properties (`dnp`, `exclude_from_bom`), pads with number, name and type, nets with their pads and the mark `+no_connect` are read from one schematic exported by each version; a word that is not known is listed, not dropped; a file that is no netlist or breaks off is refused with line and column."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.20 Paths, KiCad file versions.

Red test: cuprite-interchange::netlist_in::files_of_three_kicad_versions_read_to_the_same_board.

All three write `(export (version "E")`. The type of a pad on a no-connect mark reads `passive+no_connect`. New versions add variants of a part: read the default, list the rest. sexpr.rs keeps no line numbers yet.
