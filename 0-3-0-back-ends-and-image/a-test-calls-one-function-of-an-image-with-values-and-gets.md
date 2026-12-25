+++
id = "01MAP523Z1C8F607ZE79D7YVR9"
title = "A test calls one function of an image with values and gets its result"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:43Z"
updated = "2026-12-25T08:28:43Z"
idempotency_key = "plan-1-0-B-077"
aliases = ["plan B-077"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/call.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/tests/call.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50RWCEMXE5JV6T2MAVCQ5"

[[links]]
kind = "blocked-by"
target = "01MAP51XX5J3S1MB5TNVCJWKGD"

[[acceptance]]
text = "A call by name places words, pairs, slices and records as the header says, runs the function on an empty stack to its return and gives result, cycles and deepest stack. A function that is not in the image is an error that names it; 10,000 calls take under one second."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 28.3; 15.1.

Red test: quartzite-emu::call::a_record_goes_in_and_comes_out.

V-050 and N-063 use it. The header comes from the low-level text of the build, the address from the record. Use the same rule for places as the back end (~VCJWKGD (B-043)), in one function of quartzite-native that both call.
