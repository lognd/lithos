+++
id = "01MAP54MN1ZZN6XT7CGYPGWQTE"
title = "A board that lithos has no way to write is refused before anything is touched"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:30:05Z"
updated = "2026-12-25T08:30:05Z"
idempotency_key = "plan-1-0-D-047"
aliases = ["plan D-047"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/flash.rs"]
scope = ["conformance/lithos/M00127_flash_port_unsupported/**", "crates/lithos/lithos-cli/src/flash.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZZWXAZQNV1ATR29XYDBD"

[[acceptance]]
text = "A board whose `boot` line says `.updi` or `none(..)` ends with M00127, the ways that exist and the path of the image for another tool. No drive and no port is opened. Both sides of the case run."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: conformance/lithos/M00127_flash_port_unsupported.

Codes: M00127.

`.isp` is no longer in this list for the two AVR boards: they are written through their loaders.
