+++
id = "01MAP4Z5D5NAPJ970VJB2HQAKT"
title = "The netlist carries pull, direction and polarity of a processor pin as the board binds them"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:06Z"
updated = "2026-12-25T08:45:36Z"
idempotency_key = "plan-1-0-U-131"
aliases = ["plan U-131"]
labels = ["1.0", "area-u"]
scope = ["crates/cuprite/cuprite-board/src/netlist.rs", "crates/cuprite/cuprite-board/tests/netlist.rs", "crates/quartzite/quartzite-front/src/board/mod.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[acceptance]]
text = "`u2.pb4 as gpio.in pull(up) active_low` of first_btn gives `as: gpio.in, pull: up, active: low, dir: in`; qz reads all four, so the button program does not state the pull again; a pin without a suffix has no `pull` field, never a guessed one. The net of a switch part has its `bounce`, and a net whose safe level cup derived (a gate-driver input) has the `safe` field of a written one."
bound = false
+++

Part of: The netlist tells the program everything the board knows and the program needs.

Rules: 7.3 af; 7.17 board_netlist.

Red test: cuprite-board::netlist::the_pull_of_a_pin_is_in_the_netlist.

Pins::members (netlist.rs:358) writes pin, as and active: the suffix is read and lost. The button example also stops in qz on `net type open_drain, needed by net btn`: lift that with this ticket.
