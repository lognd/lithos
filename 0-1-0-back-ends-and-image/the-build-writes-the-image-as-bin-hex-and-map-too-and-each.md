+++
id = "01MAP4ZE1G4ZCC15TNVRSQ00KV"
title = "The build writes the image as .bin, .hex and .map too, and each reads back to the same bytes"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:15Z"
updated = "2026-12-25T08:27:15Z"
idempotency_key = "plan-1-0-B-101"
aliases = ["plan B-101"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/files.rs", "creates:crates/quartzite/quartzite-link/tests/files.rs"]
scope = ["crates/quartzite/quartzite-link/src/lib.rs", "crates/quartzite/qz/src/lib.rs", "crates/quartzite/qz/src/report.rs", "crates/quartzite/qz/tests/build.rs", "crates/quartzite/quartzite-link/src/files.rs", "crates/quartzite/quartzite-link/tests/files.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[acceptance]]
text = "`derived/quartzite/blinky/` holds the three files. `llvm-objcopy` makes the same .bin and .hex of our ELF file, and the .map lists every byte of flash and RAM by address with size, name and owner. Two builds give equal files."
bound = false
+++

Part of: The files of a build serve programmers, debuggers and people.

Rules: 29.5.2.

Red test: quartzite-link::files::the_hex_file_reads_back_to_the_image.

`Image` has the three fields, all None today. .bin starts at the lowest address of the flash, .hex needs an address record for each 64 KB. D-041 copies the .bin, V-114 packs all. The name `image_bin` leaves CLI_UNCHECKED in qz/src/report.rs.
