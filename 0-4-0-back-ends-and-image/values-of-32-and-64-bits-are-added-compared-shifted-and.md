+++
id = "01MAP53YX45EMT9A4VA16XCJR7"
title = "Values of 32 and 64 bits are added, compared, shifted and multiplied on AVR"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:43Z"
updated = "2026-12-25T08:29:43Z"
idempotency_key = "plan-1-0-B-053"
aliases = ["plan B-053"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/avr.rs", "creates:crates/quartzite/quartzite-native/tests/avr.rs"]
scope = ["crates/quartzite/quartzite-native/src/avr.rs", "crates/quartzite/quartzite-native/tests/avr.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53VH2SYCFB3N5YH6KDTC8"

[[acceptance]]
text = "2,000 random functions with values of 32 and 64 bits agree. A product of two `u16` is four `mul`, a shift by 8, 16 or 24 moves bytes, and a shift by a value is a loop whose bound is in the record."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 29.5.1.

Red test: quartzite-native::avr::random_wide_functions_agree.

`mul` leaves its product in r1:r0. A compare of n bytes is `cp` and `cpc`, and only the last one leaves right flags for a signed branch. A half that nobody reads is dropped as on Thumb.
