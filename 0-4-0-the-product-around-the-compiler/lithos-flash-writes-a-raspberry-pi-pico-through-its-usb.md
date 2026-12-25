+++
id = "01MAP54H4023EQC410X9ACQ6FY"
title = "`lithos flash` writes a Raspberry Pi Pico through its USB drive"
type = "task"
category = "todo"
priority = "medium"
points = 1
parent = "01MAP542T5PC0JJ6Y4SKVEE4TY"
reporter = "logandapp"
created = "2026-12-25T08:30:02Z"
updated = "2026-12-25T08:30:02Z"
idempotency_key = "plan-1-0-D-046"
aliases = ["plan D-046"]
labels = ["1.0", "area-d", "creates:crates/lithos/lithos-cli/src/flash.rs", "creates:crates/lithos/lithos-cli/tests/flash_verb.rs"]
scope = ["crates/lithos/lithos-cli/src/flash.rs", "crates/lithos/lithos-cli/tests/flash_verb.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZVDKXK8EXEJPFKKPH6TP"

[[links]]
kind = "blocked-by"
target = "01MAP544A9VF8PYEVXE52RBEY7"

[[links]]
kind = "blocked-by"
target = "01MAP54DSANZB7Z0APYA712F13"

[[acceptance]]
text = "With a folder that holds INFO_UF2.TXT in place of the drive the `.uf2` file of pico_adc is copied, and the run ends when the drive goes away. Without it the message says: hold BOOTSEL while you plug the board in."
bound = false
+++

Part of: `lithos flash` brings the program onto the board, and `lithos console` shows what it prints.

Rules: lithos 10.1.

Red test: lithos-cli::flash_verb::a_pico_is_written_through_its_drive.

The second boot stage of the Pico SDK is BSD-3 and may not ship here (deny.toml), so area B has to write one from the data sheet. macOS had trouble with copies to this drive in 2022: copy with plain writes, not with the Finder.
