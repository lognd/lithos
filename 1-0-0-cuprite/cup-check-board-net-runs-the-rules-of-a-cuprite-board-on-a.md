+++
id = "01MAP5526M2W7F3T8J11ZYRS9H"
title = "`cup check board.net` runs the rules of a cuprite board on a KiCad netlist"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54NY8RXDCESJA2G9MFVQZ"
reporter = "logandapp"
created = "2026-12-25T08:30:19Z"
updated = "2026-12-25T08:30:19Z"
idempotency_key = "plan-1-0-U-175"
aliases = ["plan U-175"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cup/src/main.rs", "crates/cuprite/cup/src/check.rs", "crates/cuprite/cuprite-interchange/src/lib.rs", "crates/cuprite/cup/tests/cli.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZFZSMD1WVG6XHETGS0TC"

[[links]]
kind = "blocked-by"
target = "01MAP4ZM7PR457KM0WY78E9SXJ"

[[links]]
kind = "blocked-by"
target = "01MAP54WAEJJ38YW11WAAQQYP3"

[[acceptance]]
text = "The netlist that KiCad writes for the schematic of blink_board gives the same findings and numbers as the .cup source; an LED without a resistor is refused with the references `D1` and `U1.13`; what the file cannot say (power modes, what is safe, temperature, use of a pin) is one line of the report; no netlist for a program is written."
bound = false
+++

Part of: A board drawn in KiCad is checked without a line of cuprite.

Rules: 7.12 line 56.

Red test: cup::cli::a_kicad_netlist_gives_the_findings_of_its_cup_twin.

Rulings: U-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

Build the same Board and part data that board.rs and netlist.rs give, so that no rule knows where a board came from. `cup check <board>` takes a board name today: a word that ends in .net is a file.
