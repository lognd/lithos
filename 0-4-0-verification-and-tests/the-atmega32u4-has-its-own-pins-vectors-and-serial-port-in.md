+++
id = "01MAP540T5F05EJ3V0Y46NZN5T"
title = "The ATmega32U4 has its own pins, vectors and serial port in the model"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:45Z"
updated = "2026-12-25T08:46:04Z"
idempotency_key = "plan-1-0-V-058"
aliases = ["plan V-058"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/avr/parts.rs", "creates:crates/quartzite/quartzite-world/tests/avr_32u4.rs"]
scope = ["crates/quartzite/quartzite-world/src/avr/parts.rs", "crates/quartzite/quartzite-world/tests/avr_32u4.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP53Y14MP75VN4REDAP0HYA"

[[links]]
kind = "blocked-by"
target = "01MAP53YAKPK345169WYJAZGQG"

[[links]]
kind = "blocked-by"
target = "01MAP5X9P9K4F7RCCR3MR5TSC2"

[[acceptance]]
text = "winder starts on the model of the ATmega32U4 and prints its prompt on USART1. The vectors that fire are those of its own table, and a pin that only the ATmega328P has does not exist on it."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 16.1.

Red test: quartzite-world::avr_32u4::the_winder_prints_its_prompt.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

Same blocks as the 328P at other addresses, with other vector numbers and no USART0: keep all three in the part file, no second copy of the model. USB stays without a model and is named when it is touched.
