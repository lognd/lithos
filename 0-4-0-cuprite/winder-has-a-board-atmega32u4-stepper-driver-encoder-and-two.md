+++
id = "01MAP53XQXSTYBC2570D6Q4Q50"
title = "winder has a board: ATmega32U4, stepper driver, encoder and two limit switches"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:42Z"
updated = "2026-12-25T08:29:42Z"
idempotency_key = "plan-1-0-U-234"
aliases = ["plan U-234"]
labels = ["1.0", "area-u", "creates:examples/winder/board/winder.cup", "creates:crates/cuprite/cup/tests/examples.rs"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "examples/winder/board/winder.cup", "crates/cuprite/cup/tests/examples.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZC3SAVRT3MWSKM519YAM"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCCG3R0JK09Y1BQSAKGB"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCN3ADRMH0ANM13FQV9Z"

[[links]]
kind = "blocked-by"
target = "01MAP50SJCJP6H218JP2HPZSSQ"

[[links]]
kind = "blocked-by"
target = "01MAP53W3VXFFVC3N5DAYJV4Y1"

[[acceptance]]
text = "winder.cup checks with no open row; the driver stays disabled until the program runs; a broken wire to a limit switch reads as pressed; motor supply and logic supply are two ports and either may be off alone; the netlist carries the step times of the driver; the program `winder` builds against it."
bound = false
+++

Part of: Arduino Uno, coil winder and Raspberry Pi Pico are boards that cup has checked.

Rules: 1.0/00_scope.md 3.

Red test: cup::examples::the_winder_board_has_no_open_row.

Rulings: U-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

A limit switch that closes to ground when pressed reads as free when its wire breaks: draw it normally closed. Inputs of the driver without logic supply are fed by the processor: this is the case of ~R2H0TG3 (U-055).
