+++
id = "01MAP54DSANZB7Z0APYA712F13"
title = "The build writes a UF2 file that the drive of an RP2040 takes"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:58Z"
updated = "2026-12-25T08:29:58Z"
idempotency_key = "plan-1-0-B-114"
aliases = ["plan B-114"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/files.rs", "creates:crates/quartzite/quartzite-link/tests/files.rs"]
scope = ["crates/quartzite/qz/src/lib.rs", "crates/quartzite/quartzite-link/src/files.rs", "crates/quartzite/quartzite-link/tests/files.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZE1G4ZCC15TNVRSQ00KV"

[[links]]
kind = "blocked-by"
target = "01MAP544A9VF8PYEVXE52RBEY7"

[[acceptance]]
text = "For a part with a boot ROM that shows a drive `<program>.uf2` stands beside the .bin: blocks of 512 bytes with 256 bytes of the image each, address, number, count and the family of the RP2040. A reader of the format in the test gives the .bin back, and the Pico starts it."
bound = false
+++

Part of: An image gets onto each of the four boards, and a connected part can be asked.

Rules: 29.5.2.

Red test: quartzite-link::files::the_uf2_file_reads_back_to_the_image.

Read the page of Microsoft on UF2: three magic numbers, 476 bytes of room for data, flag for the family. The ROM of the RP2040 wants 256 bytes at addresses that are multiples of 256: fill the last block. D-046 copies the file.
