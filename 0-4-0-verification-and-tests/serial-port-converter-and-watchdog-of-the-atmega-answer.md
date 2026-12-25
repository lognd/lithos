+++
id = "01MAP53YAKPK345169WYJAZGQG"
title = "Serial port, converter and watchdog of the ATmega answer their drivers"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP53WCNDN8FS6NG84KPPNHB"
reporter = "logandapp"
created = "2026-12-25T08:29:43Z"
updated = "2026-12-25T08:29:43Z"
idempotency_key = "plan-1-0-V-057"
aliases = ["plan V-057"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/avr/usart.rs", "creates:crates/quartzite/quartzite-world/src/avr/adc.rs", "creates:crates/quartzite/quartzite-world/src/avr/wdt.rs", "creates:crates/quartzite/quartzite-world/tests/avr_serial.rs"]
scope = ["crates/quartzite/quartzite-world/src/avr/usart.rs", "crates/quartzite/quartzite-world/src/avr/adc.rs", "crates/quartzite/quartzite-world/src/avr/wdt.rs", "crates/quartzite/quartzite-world/tests/avr_serial.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YRGCE4EFCCC8807TC6Z7"

[[links]]
kind = "blocked-by"
target = "01MAP4ZBTYQBPFTVHXGXY0VVC8"

[[links]]
kind = "blocked-by"
target = "01MAP4ZCXRTB8C5JH47RMAN7S1"

[[links]]
kind = "blocked-by"
target = "01MAP4ZFQ9FRT2B5NAM47Q0M87"

[[links]]
kind = "blocked-by"
target = "01MAP53WTYG5YBS6S49F0EZ61A"

[[acceptance]]
text = "uno_button prints its line at 115200 baud with the 2.1 percent error of UBRR 16 in double-speed mode, and the terminal reads it. The converter takes 13 of its clocks and 25 the first time; a late `wdr` resets the board and WDRF stays set until it is cleared."
bound = false
+++

Part of: uno_button, winder and pico_adc run on models of their own processors.

Rules: 21.4; 12.2.

Red test: quartzite-world::avr_serial::the_terminal_reads_a_line_at_115200_baud.

Rulings: V-Q1 (docs/spec/quartzite/1.0/RULINGS.md).

After a watchdog reset the watchdog stays on with its shortest time: a startup that is late to clear WDRF ends in a reset loop. The model must show this loop.
