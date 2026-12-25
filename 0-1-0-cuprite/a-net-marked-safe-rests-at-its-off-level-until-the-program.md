+++
id = "01MAP4ZC3SAVRT3MWSKM519YAM"
title = "A net marked `safe` rests at its off level until the program drives it"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP4Z0D5M56QS5PQ7MNJJH0D"
reporter = "logandapp"
created = "2026-12-25T08:27:13Z"
updated = "2026-12-25T08:27:13Z"
idempotency_key = "plan-1-0-U-034"
aliases = ["plan U-034"]
labels = ["1.0", "area-u", "creates:crates/cuprite/cuprite-board/src/undriven.rs"]
scope = ["conformance/cuprite/C50201*/**", "examples/grow_node/board/grow_node.cup", "crates/cuprite/cuprite-board/tests/corpus.rs", "crates/cuprite/cuprite-board/src/undriven.rs"]

[[links]]
kind = "blocked-by"
target = "01MA5E2RPQEPYD0V94R8J4C8D4"

[[links]]
kind = "blocked-by"
target = "01MAP4Z1Y9W8JAYF0ZGZZ9V4CY"

[[links]]
kind = "blocked-by"
target = "01MAP4Z499VT0QEGC756GM5NWJ"

[[links]]
kind = "blocked-by"
target = "01MAP4Z4VG0Y01FAJ46YZ1ZHEK"

[[acceptance]]
text = "blink_board passes: 100 kohm holds `led` low while pa5 is high impedance; without r_ledpd it is C50201 at the net; a gate held by 1 Mohm against 2 uA of leakage reaches 2 V, above its threshold of 1.2 V, and is refused with both numbers. grow_node is refused as it stands, because nothing holds ee_wp, step_cs, disp_cs and can_stb, and gets four resistors here."
bound = false
+++

Part of: Every signal of a board has one driver and a defined level.

Rules: 7.3 Safe loads; 7.5 E2.

Red test: conformance/cuprite/C50201_undriven_input__safe_behind_latch.

Codes: C50201.

Rulings: U-Q10 (docs/spec/quartzite/1.0/RULINGS.md).

~8J4C8D4 builds the first half of E2 (undriven.rs). Level = leakage x upper resistance. `safe(off: high)` needs its pull to the supply of the receiver. The two stub cases about an unmated connector go: the far side is outside the claim.
