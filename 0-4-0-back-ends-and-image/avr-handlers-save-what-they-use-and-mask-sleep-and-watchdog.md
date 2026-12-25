+++
id = "01MAP53ZFX0RNBK1SF4AY2VJPP"
title = "AVR handlers save what they use, and mask, sleep and watchdog instructions keep their places"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53SSM299MZRNT5BVZ2XW6"
reporter = "logandapp"
created = "2026-12-25T08:29:44Z"
updated = "2026-12-25T08:29:44Z"
idempotency_key = "plan-1-0-B-056"
aliases = ["plan B-056"]
labels = ["1.0", "area-b", "creates:crates/quartzite/quartzite-native/src/avr.rs", "creates:crates/quartzite/quartzite-native/tests/avr.rs"]
scope = ["crates/quartzite/quartzite-lir/src/unit.rs", "crates/quartzite/quartzite-lir/src/text.rs", "crates/quartzite/quartzite-emit/src/stage9.rs", "crates/quartzite/quartzite-native/src/avr.rs", "crates/quartzite/quartzite-native/tests/avr.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZG8S32VGD4ZSS1HV858E"

[[links]]
kind = "blocked-by"
target = "01MAP53VH2SYCFB3N5YH6KDTC8"

[[acceptance]]
text = "A function marked `handler` saves SREG and the registers it uses and ends with `reti`. `mask_raise all` reads SREG and is `cli`, `wait_open` is `sei` directly followed by `sleep`, `core wdr` is `wdr`; the image check fails when anything stands between a pair."
bound = false
+++

Part of: Functions and images run on ATmega328P and ATmega32U4.

Rules: 20.2; 29.5.1; 29.5.5.

Red test: quartzite-native::avr::sleep_follows_the_enable_at_once.

Rulings: B-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

C-141, C-144 and C-145 need it. The core runs one instruction after `sei` before it takes an interrupt. A handler that calls saves every register that a call may destroy. On a Cortex-M the word `handler` saves nothing more.
