+++
id = "01MAP55QPQN3F6EQW2D05XGRNB"
title = "KiCad 8, 9 and 10 take the exported netlist without a message"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:41Z"
updated = "2026-12-25T08:30:41Z"
idempotency_key = "plan-1-0-U-155"
aliases = ["plan U-155"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/tests/kicad_grammar.rs", "creates:docs/kicad_import_record.md"]
scope = ["docs/spec/cuprite/7_20_interchange.md", "crates/cuprite/cuprite-interchange/tests/kicad_grammar.rs", "docs/kicad_import_record.md"]

[[links]]
kind = "blocked-by"
target = "01MAP5580C5KGZSFQQERFYZ07A"

[[links]]
kind = "blocked-by"
target = "01MAP55C6TVXDGC60A5PS31DCT"

[[acceptance]]
text = "A test holds the export to the words that the netlist reader of KiCad knows; a person imports esc_a and quad_fc in each of the three versions into an empty board and the record gives version, count of footprints and count of nets and no message; the saved board then passes our own layout comparison."
bound = false
+++

Part of: A board leaves cup as a netlist for KiCad and as a parts list for a shop.

Rules: 7.20 A new board, KiCad file versions.

Red test: cuprite-interchange::kicad_grammar::the_export_uses_only_words_kicad_reads.

kicad-cli has no command that puts a netlist into a board, so the last step is by hand, once for each release. The words are in the netlist reader of the KiCad source.
