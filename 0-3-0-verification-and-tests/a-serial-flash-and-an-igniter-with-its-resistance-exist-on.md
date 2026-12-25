+++
id = "01MAP52ZA5C6H0GWWP29W1WRWV"
title = "A serial flash and an igniter with its resistance exist on the simulated board"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP524GHWP5C96ZBWYCJKSDX"
reporter = "logandapp"
created = "2026-12-25T08:29:11Z"
updated = "2026-12-25T08:29:11Z"
idempotency_key = "plan-1-0-V-137"
aliases = ["plan V-137"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/parts/serial_flash.rs", "creates:crates/quartzite/quartzite-world/src/parts/igniter.rs", "creates:crates/quartzite/quartzite-world/tests/flash_igniter.rs"]
scope = ["crates/quartzite/quartzite-world/src/parts/serial_flash.rs", "crates/quartzite/quartzite-world/src/parts/igniter.rs", "crates/quartzite/quartzite-world/tests/flash_igniter.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP52MY4AS218N2F5MQ76SWH"

[[acceptance]]
text = "The flash answers its identity, writes one page and erases one sector in the times of its part file, refuses a write without the enable command and one that crosses a page, and keeps its bytes over a power cut except the page that was being written. The igniter is a resistance that opens after its firing current has flowed for its time; its reading circuit sees it whole, open or shorted."
bound = false
+++

Part of: Buses, storage and sleep exist on the simulated board.

Rules: page 17.

Red test: quartzite-world::flash_igniter::a_cut_page_is_lost_alone.

For D-133 and D-134. Who writes the driver does not write these models (V-Q1).
