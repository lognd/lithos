+++
id = "01MAP52JW79930VQ14HJBEX0RG"
title = "`std.control.pid` is a function in quartzite and gives the bits of the one in the compiler"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5279NRC4VSTWBZ22C0AXW"
reporter = "logandapp"
created = "2026-12-25T08:28:58Z"
updated = "2026-12-25T08:45:50Z"
idempotency_key = "plan-1-0-D-162"
aliases = ["plan D-162"]
labels = ["1.0", "area-d", "creates:packages/std.control/**", "creates:tools/std_reference.py"]
scope = ["crates/quartzite/quartzite-mid/src/body/pid.rs", "crates/quartzite/quartzite-front/src/items/decl.rs", "packages/std.control/**", "tools/std_reference.py"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[links]]
kind = "blocked-by"
target = "01MAP520MKXY8B38AEGZMH2NGA"

[[links]]
kind = "blocked-by"
target = "01MAP5222H9S8S4K8KF37V34QA"

[[links]]
kind = "blocked-by"
target = "01MAP522MYENAQXAX2NSJB74W7"

[[links]]
kind = "blocked-by"
target = "01MAP527QFV6Y2FXAVMSJDK5WJ"

[[links]]
kind = "blocked-by"
target = "01MAP528PV8X4SKVFAARBVKG7C"

[[acceptance]]
text = "For the settings of the motor and of nine others 100,000 random steps give the same output and the same state as body/pid.rs, which is deleted then. The motor loop takes at most 5 percent more time. A gain with a wrong unit is refused by its type alone."
bound = false
+++

Part of: std.control is written in quartzite, and each function gives the numbers of its law.

Rules: lithos 4.12; quartzite 34.0.

Red test: packages/std.control/tests/pid.qz.

body/pid.rs has 632 lines for kd = 0 without a filter. The period of the run line has to reach the function: `ts` is derived (4.12). Integers of the lowering: N14-L459. Delete the entries of STD_FNS in decl.rs one by one.
