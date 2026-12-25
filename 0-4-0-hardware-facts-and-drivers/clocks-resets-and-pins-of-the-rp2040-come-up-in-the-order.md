+++
id = "01MAP5XAY9KYAVKBEMAE19A0DP"
title = "Clocks, resets and pins of the RP2040 come up in the order that the part demands"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:35Z"
updated = "2026-12-25T08:43:35Z"
idempotency_key = "plan-1-0-H-215"
aliases = ["plan H-215"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/rp2040_run.rs"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-front/src/facts/build.rs", "crates/quartzite/qz/tests/rp2040_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP5WGXAEFBB4FTVS275XT9B"

[[links]]
kind = "blocked-by"
target = "01MAP5XA07TNTC0803RB3S12C9"

[[acceptance]]
text = "The start of pico_adc switches to the crystal, locks both PLLs, runs the core at 125 MHz and the converter at 48 MHz, releases each used block from its reset and waits for its done bit; an LED pin gets level, function and direction in this order; each wait has a limit; the scripted registers see exactly this order."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 20.0; 16.1.

Red test: qz::rp2040_run::each_block_leaves_its_reset_before_it_is_used.

Registers XOSC, PLL_SYS, PLL_USB, CLOCKS, RESETS, IO_BANK0, PADS_BANK0, SIO. The tick of the watchdog is set from the crystal here, or it never counts. After a watchdog reset the clocks still run: go to the crystal first. ~F9YT99M (C-132) runs the tasks.
