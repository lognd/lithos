+++
id = "01MAP54TTMB18SMYAP3MJWZ5CB"
title = "An object that brings or asks for what a linked object may not is refused by name"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54QCCCXZKEFK962S6H2JD"
reporter = "logandapp"
created = "2026-12-25T08:30:12Z"
updated = "2026-12-25T08:30:12Z"
idempotency_key = "plan-1-0-B-122"
aliases = ["plan B-122"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-link/src/import.rs", "creates:crates/quartzite/quartzite-link/tests/import.rs"]
scope = ["conformance/quartzite/Q84421_extern_object_escapes/**", "conformance/quartzite/Q84423_extern_relocation_unsupported/**", "crates/quartzite/quartzite-link/src/import.rs", "crates/quartzite/quartzite-link/tests/import.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP54QTQ89CVN916CWCMV61J"

[[acceptance]]
text = "An undefined `__aeabi_idiv` or weak name, a common symbol, a table of constructors, a vector name and thread-local data are Q84421 with object, symbol and what to do. Any other relocation, a big-endian file and an AVR object are Q84423. 1,000 damaged files give an error and no crash."
bound = false
+++

Part of: A C function is linked under the same checks as our own code.

Rules: 29.5.2; 41.10a.

Red test: conformance/quartzite/Q84421_extern_object_escapes.

Codes: Q84421 Q84423.

Rulings: B-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

On a Cortex-M0+ a division or an `f32` in C calls the library of the compiler (tried: `__aeabi_idiv`, `__aeabi_fadd`): the block then lists that archive beside the object. The names that may not appear are those of the vectors and of our own runtime.
