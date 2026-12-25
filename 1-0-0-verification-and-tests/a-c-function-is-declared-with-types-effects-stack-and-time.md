+++
id = "01MAP54WKNFNQRNQMHTFZ589KJ"
title = "A C function is declared with types, effects, stack and time, or refused at what is missing"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:14Z"
updated = "2026-12-25T08:30:14Z"
idempotency_key = "plan-1-0-V-125"
aliases = ["plan V-125"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-front/src/items/extern_c.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/mod.rs", "conformance/quartzite/Q29203_extern_contract_incomplete/**", "crates/quartzite/quartzite-front/src/items/extern_c.rs"]

[[acceptance]]
text = 'An `extern "C"` block with header, object file, `ram`, and one function with `budget`, `stack` and `effects()` is read. Without `stack` it is Q29203 at the function with the clause to write, and a clause written twice is the same code; `uses`, `calls`, `static` and `export` are refused as reserved.'
bound = false
+++

Part of: C code of a vendor is linked under a written contract.

Rules: 41.10a.

Red test: conformance/quartzite/Q29203_extern_contract_incomplete.

Codes: Q29203.

Rulings: V-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

No line of this section exists in a crate. Types of 1.0: integers of fixed width, bool, f32, a slice as pointer and length, `&mut` of a scalar. A struct in a parameter is refused as reserved.
