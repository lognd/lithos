+++
id = "01MAP53W3VXFFVC3N5DAYJV4Y1"
title = "The parts of the winder have part files"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP53TSKQ9WMW8M1Q6JD0R0P"
reporter = "logandapp"
created = "2026-12-25T08:29:40Z"
updated = "2026-12-25T08:29:40Z"
idempotency_key = "plan-1-0-U-233"
aliases = ["plan U-233"]
labels = ["1.0", "area-u", "creates:examples/winder/pkgs/lib.winder/facets.cupp", "creates:crates/cuprite/cuprite-front/tests/real_parts.rs"]
scope = ["examples/winder/pkgs/lib.winder/facets.cupp", "crates/cuprite/cuprite-front/tests/real_parts.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[links]]
kind = "blocked-by"
target = "01MAP53V7HKNJTTJ4Y5S802BWZ"

[[acceptance]]
text = "Two step and direction drivers, a motor with 200 steps a turn, an encoder with 600 lines, limit switches that are normally closed, two power inputs and a serial connector, all parts that one can buy, have part files with sources; the file of the driver states the shortest step pulse, the setup time of the direction and the level that disables it."
bound = false
+++

Part of: Arduino Uno, coil winder and Raspberry Pi Pico are boards that cup has checked.

Rules: 7.3b.

Red test: cuprite-front::real_parts::the_winder_parts_have_a_maker_and_a_page.

Rulings: U-Q7 (docs/spec/quartzite/1.0/RULINGS.md).

Ruling D-Q4: the winder is a design of this project, no machine in the field. Choose the driver by its data sheet and name it; the common ones differ in step timing and in the level at rest of the enable pin. 5 turns a second, 5 turns/s^2, a guide screw of 2 mm a turn.
