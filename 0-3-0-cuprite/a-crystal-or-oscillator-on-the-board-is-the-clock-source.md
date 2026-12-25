+++
id = "01MAP52FWESNJY128SCY4YAXT1"
title = "A crystal or oscillator on the board is the clock source that the program may name"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP52FEPFF0CRX6MF32T3GWQ"
reporter = "logandapp"
created = "2026-12-25T08:28:55Z"
updated = "2026-12-25T08:28:55Z"
idempotency_key = "plan-1-0-U-133"
aliases = ["plan U-133"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-front/src/facet.rs", "crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "examples/grow_node/pkgs/lib.grow/facets.cupp", "crates/quartzite/quartzite-front/src/board/mod.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[acceptance]]
text = "The netlist of grow_node lists the 32.768 kHz crystal with its tolerance on pc14 and pc15; the 16 MHz of an Arduino Uno and the 12 MHz of a Pico read the same way; qz takes frequency and tolerance of a clock from it; a program that names a crystal the board does not have is refused."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: 7.3b; decision Q726.

Red test: cuprite-board::netlist::a_crystal_is_a_clock_source_in_the_netlist.

Rulings: U-Q6 (docs/spec/quartzite/1.0/RULINGS.md).

The part file osc_8m_50ppm already has `clock: { f, stability }` and no reader. xtal_32k has pins only. The program states the frequency itself today.
