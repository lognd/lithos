+++
id = "01MAP534WFKTJ3H396DDRVXPCE"
title = "What does not fit into a memory is refused at the line that asks for it, with the largest owners"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:29:16Z"
updated = "2026-12-25T08:29:16Z"
idempotency_key = "plan-1-0-B-097"
aliases = ["plan B-097"]
labels = ["1.0", "area-b"]
scope = ["crates/quartzite/quartzite-link/src/layout.rs", "crates/quartzite/qz/src/source.rs", "conformance/quartzite/Q88001_placement_no_region/**", "conformance/quartzite/Q88002_placement_region_overlap/**", "conformance/quartzite/Q88003_region_capacity_exceeded/**", "crates/quartzite/quartzite-link/tests/link.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZB8ZRVTMNVKV24D4PMV2"

[[acceptance]]
text = "A static array of 200 KB is Q88003 at its line with need, room and the five largest owners; `frames:` in a memory that the part does not have is Q88001 at the word; two memories of a part file that overlap are Q88002 at the second. Both sides of the three cases pass."
bound = false
+++

Part of: The record of an image is complete, and time, stack and sizes are computed from it.

Rules: 24.1; 24.1a.

Red test: conformance/quartzite/Q88003_region_capacity_exceeded.

Codes: Q88001 Q88002 Q88003.

The linker raises all three without a place in the source: carry the span of each item into its object. An image without room for its stack is the same Q88003. V-087 gives a limit below the size of the part: take the limit as an argument.
