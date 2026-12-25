+++
id = "01MAP557Q2N21SC4H4S00JA1SW"
title = "A part keeps its reference when the board changes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:25Z"
updated = "2026-12-25T08:30:25Z"
idempotency_key = "plan-1-0-U-152"
aliases = ["plan U-152"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/refs.rs", "creates:crates/cuprite/cup/src/export.rs"]
scope = ["crates/cuprite/cup/tests/cli.rs", "crates/cuprite/cuprite-interchange/src/refs.rs", "crates/cuprite/cup/src/export.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZV4CHDYKMZ2EA3B62MY3"

[[acceptance]]
text = "After a first export a resistor inserted above r_led gets the next free number and r_led stays R1; the number of a deleted part is not used again; the list stands in a file beside the board source; one number for two parts is C53120 at both lines; a declared `refdes` line wins."
bound = false
+++

Part of: A board leaves cup as a netlist for KiCad and as a parts list for a shop.

Rules: 7.20 R1 to R3, R7.

Red test: cup::cli::a_new_resistor_does_not_renumber_the_others.

Rulings: U-Q14 (docs/spec/quartzite/1.0/RULINGS.md).

check_refdes (netlist.rs:99) reads the declared lines. The text freezes the map with `lithos lock`; R4 and R5 (several boards for one layout) leave 1.0.
