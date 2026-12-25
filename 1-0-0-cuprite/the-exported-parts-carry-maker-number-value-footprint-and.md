+++
id = "01MAP5580C5KGZSFQQERFYZ07A"
title = "The exported parts carry maker, number, value, footprint and whether they are fitted"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:25Z"
updated = "2026-12-25T08:30:25Z"
idempotency_key = "plan-1-0-U-153"
aliases = ["plan U-153"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-interchange/src/netlist_out.rs", "creates:crates/cuprite/cup/src/export.rs"]
scope = ["crates/cuprite/cup/tests/cli.rs", "examples/*/pkgs/*/facets.cupp", "crates/cuprite/cuprite-interchange/src/netlist_out.rs", "crates/cuprite/cup/src/export.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZV4CHDYKMZ2EA3B62MY3"

[[acceptance]]
text = "Each part has its footprint, `MPN` and `Manufacturer`; the value of a resistor reads `10kohm 5% 0402` (R10); each test point is a part TP<n> with the pad of its class (R9); a part without a footprint or number is listed at the end of the run with its path; mounting holes are marked as not in the parts list."
bound = false
+++

Part of: A board leaves cup as a netlist for KiCad and as a parts list for a shop.

Rules: 7.20 R8, R9, R10; 7.20a.

Red test: cup::cli::the_export_of_quad_fc_names_every_footprint_and_number.

Most example part files have no `footprint`: add the KiCad library name where the package is a standard one. KiCad reads `(property (name "dnp"))` and `(property (name "exclude_from_bom"))`.
