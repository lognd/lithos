+++
id = "01MAP552GJ6QXVQ5ZEGXASHJCP"
title = "A call of a C function is typed, stands in `unsafe`, and runs in the emulator"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP54T2J34G0YZKWB8XH4J56"
reporter = "logandapp"
created = "2026-12-25T08:30:20Z"
updated = "2026-12-25T08:30:20Z"
idempotency_key = "plan-1-0-V-126"
aliases = ["plan V-126"]
labels = ["1.0", "area-v", "creates:crates/quartzite/qz/tests/extern_c.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/fnbody.rs", "crates/quartzite/quartzite-mid/src/body/call.rs", "crates/quartzite/qz/tests/extern_c.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5259DM6KM5Q45DNTQ36F6"

[[links]]
kind = "blocked-by"
target = "01MAP54QTQ89CVN916CWCMV61J"

[[links]]
kind = "blocked-by"
target = "01MAP54TTMB18SMYAP3MJWZ5CB"

[[links]]
kind = "blocked-by"
target = "01MAP54V49CJ3WFHPWWRMHA02N"

[[links]]
kind = "blocked-by"
target = "01MAP54WKNFNQRNQMHTFZ589KJ"

[[acceptance]]
text = "`let y = unsafe { fir_q15(x) };` links the function of the object file and passes arguments by the C convention of the processor. On 1000 inputs the emulator gives what a host build of the same C file gives; a wrong argument type and a call outside `unsafe` are refused."
bound = false
+++

Part of: C code of a vendor is linked under a written contract.

Rules: 41.10a.

Red test: qz::extern_c::a_c_function_gives_the_value_of_the_host_build.

Rulings: V-Q9 (docs/spec/quartzite/1.0/RULINGS.md).

A result narrower than 32 bits comes back extended by the callee on Arm, but not by every old compiler: extend again. The test needs the C compiler that CI pins for the `cc` oracle.
