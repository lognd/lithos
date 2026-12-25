+++
id = "01MAP53YAKPK345169WYJAZGQG"
title = "Serial port and watchdog of the ATmega answer their drivers"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:43Z"
updated = "2026-12-25T08:46:03Z"
idempotency_key = "plan-1-0-V-057"
aliases = ["plan V-057"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/avr/usart.rs", "creates:crates/quartzite/quartzite-world/src/avr/adc.rs", "creates:crates/quartzite/quartzite-world/src/avr/wdt.rs", "creates:crates/quartzite/quartzite-world/tests/avr_serial.rs"]
scope = ["crates/quartzite/quartzite-world/src/avr/usart.rs", "crates/quartzite/quartzite-world/src/avr/adc.rs", "crates/quartzite/quartzite-world/src/avr/wdt.rs", "crates/quartzite/quartzite-world/tests/avr_serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4ZBTYQBPFTVHXGXY0VVC8"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP53WTYG5YBS6S49F0EZ61A"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[links]]
kind = "blocked-by"
target = "01MAP5XAADNG4T89A11XED7J2B"

[[acceptance]]
text = "uno_button prints its line at 57,600 baud with divisor 34 in double-speed mode, 0.8 percent slow, and the terminal reads it; with `baud: 115_200 +/- 2.5%` it reads it as well. A late `wdr` resets the board and WDRF stays set until it is cleared."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 21.4; 12.2.

Red test: quartzite-world::avr_serial::the_terminal_reads_a_line_at_115200_baud.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

After a watchdog reset the watchdog stays on with its shortest time: a startup that is late to clear WDRF ends in a reset loop. The model must show this loop.
