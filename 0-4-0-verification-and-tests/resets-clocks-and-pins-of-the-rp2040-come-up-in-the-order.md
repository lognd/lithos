+++
id = "01MAP545G2VBCT4H04XBWBMY3R"
title = "Resets, clocks and pins of the RP2040 come up in the order that the part demands"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:50Z"
updated = "2026-12-25T08:46:07Z"
idempotency_key = "plan-1-0-V-059"
aliases = ["plan V-059"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/rp2040/clocks.rs", "creates:crates/quartzite/quartzite-world/src/rp2040/pins.rs", "creates:crates/quartzite/quartzite-world/tests/rp2040_clocks.rs"]
scope = ["crates/quartzite/quartzite-world/src/rp2040/clocks.rs", "crates/quartzite/quartzite-world/src/rp2040/pins.rs", "crates/quartzite/quartzite-world/tests/rp2040_clocks.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP53YM0PWSEYD7FF76TA0S5"

[[links]]
kind = "blocked-by"
target = "01MAP5X9CFHQ52QP2G5AYMWCYY"

[[links]]
kind = "blocked-by"
target = "01MAP5XA07TNTC0803RB3S12C9"

[[acceptance]]
text = "The startup of pico_adc releases each block from reset and waits for its done bit; a block that is used while in reset ends the test with its name. Crystal and PLL lock after their time, the core runs at 125 MHz, and SIO sets a pin in one cycle."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 16.2.

Red test: quartzite-world::rp2040_clocks::a_block_in_reset_is_named.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Each register exists four times: plain, XOR, set and clear, at offsets of 0x1000. The boot ROM and the second stage in flash run first; start the model where the second stage hands over, and say so.
