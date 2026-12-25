+++
id = "01MAP51XX5J3S1MB5TNVCJWKGD"
title = "A function takes and returns as many words as its header says"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP51W6VEX5QG0YYA52HZMSG"
reporter = "logandapp"
created = "2026-12-25T08:28:37Z"
updated = "2026-12-25T08:28:37Z"
idempotency_key = "plan-1-0-B-043"
aliases = ["plan B-043"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/select.rs", "creates:crates/quartzite/quartzite-native/tests/calls.rs"]
scope = ["crates/quartzite/quartzite-native/src/thumb.rs", "crates/quartzite/quartzite-mid/src/body/call.rs", "crates/quartzite/quartzite-native/src/select.rs", "crates/quartzite/quartzite-native/tests/calls.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[acceptance]]
text = "A function with a slice, a layout of 12 bytes and three numbers as parameters and a layout of 24 bytes as result gives the values of the interpreter when it is called from a task and from a function; a layout of 12 bytes is copied by three loads and three stores, one of 200 bytes by a loop."
bound = false
+++

Part of: Wide values, records and `f32` have code on the Cortex-M4F.

Rules: 29.5.2; 15.1.

Red test: quartzite-native::calls::a_layout_goes_in_and_out.

thumb.rs refuses more than four words. Word five and on lie on the stack at the call (AAPCS), so the frame grows by the largest call. A result over four words is written through an address that the caller hands over: a slot, never a static (E-018).
