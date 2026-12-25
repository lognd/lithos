+++
id = "01MAP53VH2SYCFB3N5YH6KDTC8"
title = "Functions over bytes and 16-bit values run as AVR code"
type = "task"
category = "todo"
priority = "medium"
points = 5
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:40Z"
updated = "2026-12-25T08:29:40Z"
idempotency_key = "plan-1-0-B-052"
aliases = ["plan B-052"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/avr.rs", "creates:crates/quartzite/quartzite-native/src/place.rs", "creates:crates/quartzite/quartzite-native/tests/avr.rs"]
scope = ["crates/quartzite/quartzite-native/src/lib.rs", "crates/quartzite/quartzite-native/src/avr.rs", "crates/quartzite/quartzite-native/src/place.rs", "crates/quartzite/quartzite-native/tests/avr.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVWTWQ9QYWSNVYP26FMV"

[[links]]
kind = "blocked-by"
target = "01MAP50MDS21025A0CWXPGRMAY"

[[links]]
kind = "blocked-by"
target = "01MAP53T7B1BZ6NRVDWD7XV7BR"

[[links]]
kind = "blocked-by"
target = "01MAP53TGQ6501EETS3C286J76"

[[acceptance]]
text = "2,000 random functions with values of 1, 8 and 16 bits, loops, calls and slots agree between the interpreter and the AVR core of the emulator. `u8 + u8` is one instruction, a 16-bit sum two, a 16-bit counter one `adiw`; a branch over more than 64 words goes round a jump."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 29.1; 29.5.2.

Red test: quartzite-native::avr::random_byte_functions_agree.

Each byte of a value is placed alone, with pairs for `movw`, `adiw` and the pointers X, Y, Z; only r16 to r31 take constants. Call rule of avr-gcc: arguments from r24 down, r2 to r17, r28 and r29 kept over calls. No register is zero by habit.
