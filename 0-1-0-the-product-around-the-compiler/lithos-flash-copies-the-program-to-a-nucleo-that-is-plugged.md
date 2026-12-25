+++
id = "01MAP4ZVDKXK8EXEJPFKKPH6TP"
title = "`lithos flash` copies the program to a Nucleo that is plugged in and says what it did"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YZQRG105457K6G3TQHJ9"
reporter = "logandapp"
created = "2026-12-25T08:27:28Z"
updated = "2026-12-25T08:27:28Z"
idempotency_key = "plan-1-0-D-041"
aliases = ["plan D-041"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/flash.rs", "creates:crates/lithos/lithos-cli/tests/flash_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/flash.rs", "crates/lithos/lithos-cli/tests/flash_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZE1G4ZCC15TNVRSQ00KV"

[[links]]
kind = "blocked-by"
target = "01MAP4ZRYS13PDJG9XH5T8F52R"

[[acceptance]]
text = "It checks, builds, finds the drive of the board, copies the flat image and prints its size and the name of the drive. In the test a folder with the files of that drive stands in for it; a FAIL.TXT that appears gives exit 1 and its words; after a failed check nothing is copied."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: lithos-cli::flash_verb::the_image_reaches_the_drive_of_the_board.

The drive needs no driver and no other tool. Read in ST UM2505 and UM2448 which files it shows and how it reports a failure. Look in /proc/mounts, /media, /run/media, /Volumes and D: to Z:. The way through a debug probe is D-048 with area B.
