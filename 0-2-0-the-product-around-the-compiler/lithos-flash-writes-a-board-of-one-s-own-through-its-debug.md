+++
id = "01MAP51EWWZHMX3VMZ14WFF6GH"
title = "`lithos flash` writes a board of one's own through its debug header"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP50XMHZJ690ARCEJF0NVG3"
reporter = "logandapp"
created = "2026-12-25T08:28:21Z"
updated = "2026-12-25T08:28:21Z"
idempotency_key = "plan-1-0-D-048"
aliases = ["plan D-048"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/flash.rs", "creates:crates/lithos/lithos-cli/tests/flash_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/flash.rs", "crates/lithos/lithos-cli/tests/flash_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z548PNTQRRJM21HPR6CW"

[[links]]
kind = "blocked-by"
target = "01MAP4ZZWXAZQNV1ATR29XYDBD"

[[acceptance]]
text = "With a scripted probe `lithos flash` of bldc_esc writes, reads back and compares the image and prints name and serial number of the probe. Two probes are refused with both numbers and the option that picks one. A part that is not the one of the board is refused before the first write."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: lithos-cli::flash_verb::a_probe_on_another_part_is_refused.

The Nucleo can be written both ways: the probe is taken when it answers, else the drive. The bring-up of area V needs the probe, because a drive cannot be read back.
