+++
id = "01MAP54JZT1TH2P6NYESFZG5J4"
title = "On a Cortex-M0+ a fault makes the pins safe, keeps its cause and resets"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53ZS1ZK01ZF76WCW0ZMRP"
reporter = "logandapp"
created = "2026-12-25T08:30:04Z"
updated = "2026-12-25T08:46:15Z"
idempotency_key = "plan-1-0-E-119"
aliases = ["plan E-119"]
labels = ["1.0", "area-e"]
scope = ["crates/quartzite/quartzite-mid/src/rt/units.rs", "crates/quartzite/quartzite-mid/src/rt/mod.rs", "crates/quartzite/quartzite-mid/tests/runtime.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZN3101X68603SZR4V86B"

[[links]]
kind = "blocked-by"
target = "01MAP4ZW7EVWABJGAPQY4JZ0DM"

[[links]]
kind = "blocked-by"
target = "01MAP5413GA997CZXC45STT43X"

[[links]]
kind = "blocked-by"
target = "01MAP544A9VF8PYEVXE52RBEY7"

[[links]]
kind = "blocked-by"
target = "01MAP5X8E8ZJV29246D7AGRR95"

[[links]]
kind = "blocked-by"
target = "01MAP5X9CFHQ52QP2G5AYMWCYY"

[[links]]
kind = "blocked-by"
target = "01MAP5XA07TNTC0803RB3S12C9"

[[links]]
kind = "blocked-by"
target = "01MAP5XBW19D6VK3PXKC2NYTW9"

[[acceptance]]
text = "The panic path of pico_adc takes the PWM pins from the timer and drives them safe, writes a record without fault status words and resets the part with its pads."
bound = false
+++

Part of: A fault makes the pins safe, keeps its cause and resets the part, on each of the four processors.

Rules: 23.3.

Red test: quartzite-mid::runtime::the_rp2040_panic_path_resets_with_a_record.

Rulings: E-Q4 (docs/spec/quartzite/1.0/RULINGS.md).

ARMv6-M has no CFSR and no BASEPRI. NOT VERIFIED: which blocks the reset request of the core resets on the RP2040. Read the data sheet before you choose it over the trigger bit of the watchdog. The judge is ref/panic_path.py. SYSRESETREQ of an RP2040 may reset the core alone: the part file names the reset that also resets the pads.
