+++
id = "01MAP4ZZWXAZQNV1ATR29XYDBD"
title = "Each way in which flashing fails names its cause and what to do on this computer"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:33Z"
updated = "2026-12-25T08:27:33Z"
idempotency_key = "plan-1-0-D-042"
aliases = ["plan D-042"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/flash.rs", "creates:crates/lithos/lithos-cli/tests/flash_verb.rs"]
scope = ["conformance/lithos/M00114_flash_failed/**", "conformance/lithos/M00122_engine_absent/**", "crates/lithos/lithos-cli/src/flash.rs", "crates/lithos/lithos-cli/tests/flash_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVDKXK8EXEJPFKKPH6TP"

[[acceptance]]
text = "A table holds the causes: no board, two boards, a drive that is not mounted or refuses, a port in use, no right to the port. Each has a sentence and a fix for this system and is tested with scripted folders and ports. A missing probe program is M00122 with the line that installs it. Both sides of both cases run."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: conformance/lithos/M00114_flash_failed.

Codes: M00114 M00122.

Fixes that differ: `udisksctl mount` on a Linux that mounts nothing by itself, the group dialout or uucp, brltty that takes CH340 ports on Ubuntu, a driver for CH340 on Windows. The rows about ports are used from M4 on.
