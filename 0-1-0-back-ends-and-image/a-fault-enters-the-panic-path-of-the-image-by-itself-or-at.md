+++
id = "01MAP4Z5YDW0F63BNQ6N24FVVC"
title = "A fault enters the panic path of the image, by itself or at an instruction that a test names"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4YTYH0FAGNFJDT09QEHW0"
reporter = "logandapp"
created = "2026-12-25T08:27:06Z"
updated = "2026-12-25T08:27:06Z"
idempotency_key = "plan-1-0-B-073"
aliases = ["plan B-073"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-emu/tests/faults.rs"]
scope = ["crates/quartzite/quartzite-emu/src/lib.rs", "crates/quartzite/quartzite-emu/tests/faults.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4Z3E6MHA5C1G9TH6D9H9Y"

[[acceptance]]
text = "`udf`, an address that nobody answers, an access that the core refuses and code outside the flash enter the vector of the HardFault with the frame on the stack. `fault_at(n)` takes it in front of the n-th instruction. A fault inside the panic path ends the run as `locked up`."
bound = false
+++

Part of: The Cortex-M4F of the emulator takes interrupts, faults and resets and counts its cycles.

Rules: 23.3; 23.5.

Red test: quartzite-emu::faults::an_undefined_instruction_enters_the_panic_path.

`udf` ends the run with the number in r0 today; keep that for runs of one function. Set CFSR, HFSR, MMFAR and BFAR as the manual says, E-116 stores them. E-134 takes a fault at each instruction of `current`: make a copy of the machine cheap.
