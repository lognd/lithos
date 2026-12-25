+++
id = "01MAP55KM8YZYV35JN0W2CYG9C"
title = "The editor shows type, unit and range of a name, and the pin of a net"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54PN6FZ7MF286AK2N937H"
reporter = "logandapp"
created = "2026-12-25T08:30:37Z"
updated = "2026-12-25T08:30:37Z"
idempotency_key = "plan-1-0-D-066"
aliases = ["plan D-066"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-lsp/**"]
scope = ["crates/lithos/lithos-lsp/**"]

[[links]]
kind = "blocked-by"
target = "01MAP557DC2ACC49YPQ2SBN8BH"

[[links]]
kind = "blocked-by"
target = "01MAP55BAHH4MVNXE50237FKW5"

[[links]]
kind = "blocked-by"
target = "01MAP55D45F6BTXF4B29D2ZWWV"

[[acceptance]]
text = "On the reading of adc_batt it shows unit, bound and sensor chain, on `board.led` the pin, its function and its safe level, on a function its header and its `///` text. The answers for adc_batt and bldc_esc are golden files."
bound = false
+++

Part of: The editor shows mistakes, declarations and types while one types.

Rules: lithos 14.1 regolith-lsp.

Red test: lithos-lsp::dialogue::the_hovers_of_adc_batt_are_the_committed_ones.

Rulings: D-Q2 (docs/spec/quartzite/1.0/RULINGS.md).
