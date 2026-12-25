+++
id = "01MAP51EM14JYCSNK2D1EE8447"
title = "Models and the real part give the same register traces for the same small programs"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP50TPFHHTC5BTSQ0415F5M"
reporter = "logandapp"
created = "2026-12-25T08:28:21Z"
updated = "2026-12-25T08:28:21Z"
idempotency_key = "plan-1-0-V-103"
aliases = ["plan V-103"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/tests/against_part.rs", "creates:crates/quartzite/quartzite-world/tests/traces/**"]
scope = ["crates/quartzite/quartzite-world/tests/against_part.rs", "crates/quartzite/quartzite-world/tests/traces/**"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z9XE0W1RKXNS4GKQZ2DR"

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP4ZB0GBTCEX1P0ES62HJEF"

[[links]]
kind = "blocked-by"
target = "01MAP4ZBTYQBPFTVHXGXY0VVC8"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP4ZHCWGRJ9BENJ65GNDS2T"

[[links]]
kind = "blocked-by"
target = "01MAP514Y9MT669D3AXMJY3BTQ"

[[acceptance]]
text = "Twelve small programs for clocks, pins, timers, watchdog, serial port and converter ran once on a G474, and their register reads are stored with date and part number. The models give the same values, or the difference stands in a list with the paragraph of the manual."
bound = false
+++

Part of: The bring-up of a board is a list of steps, and each run leaves a record.

Rules: 28.1.

Red test: quartzite-world::against_part::the_stored_traces_of_the_part_agree.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

The only check of the models that does not come from our reading of the manual. Compare order and values exactly, times within one tick. Record once, replay in CI from then on.
