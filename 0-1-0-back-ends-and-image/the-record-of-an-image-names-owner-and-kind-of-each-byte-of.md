+++
id = "01MAP4ZB8ZRVTMNVKV24D4PMV2"
title = "The record of an image names owner and kind of each byte of flash and RAM"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:12Z"
updated = "2026-12-25T08:27:12Z"
idempotency_key = "plan-1-0-B-091"
aliases = ["plan B-091"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-obj/src/annotation.rs", "crates/quartzite/quartzite-link/src/resolve.rs", "crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-emit/src/stage9/layout.rs", "crates/quartzite/quartzite-mid/src/types.rs", "crates/quartzite/quartzite-link/tests/link.rs"]

[[acceptance]]
text = "The annotation file of hello_blink lists vectors, functions, pools, tables, each `static` and `shared`, runtime words, gaps, stack and `noinit` with address, size and owner; the parts of flash add up to the image, those of RAM to what is reserved. Regions, extents, roots and start steps stand in it too."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 29.5.3; 27.4.

Red test: quartzite-link::link::the_owners_add_up_to_the_image.

Missing today: functions[].root, regions[], extents[], startup, all data, slots of frames. Stage 9 gets them beside the file as `ImageFacts`. AN8 to AN11 run, yet their four names still stand in UNCHECKED_SLICE_2: take them out.
