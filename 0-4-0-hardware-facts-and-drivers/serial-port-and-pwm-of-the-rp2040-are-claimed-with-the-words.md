+++
id = "01MAP5XCFS184X1Z081TTAZ92Q"
title = "Serial port and PWM of the RP2040 are claimed with the words of the other processors"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:36Z"
updated = "2026-12-25T08:43:36Z"
idempotency_key = "plan-1-0-H-218"
aliases = ["plan H-218"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/rp2040_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/items/pwm.rs", "crates/quartzite/quartzite-mid/src/usart.rs", "crates/quartzite/quartzite-mid/src/pwm.rs", "crates/quartzite/qz/tests/rp2040_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[links]]
kind = "blocked-by"
target = "01MAP5WW254T3SM41DJFX44SZ6"

[[links]]
kind = "blocked-by"
target = "01MAP5XAY9KYAVKBEMAE19A0DP"

[[links]]
kind = "blocked-by"
target = "01MAP5XBW19D6VK3PXKC2NYTW9"

[[acceptance]]
text = "UART0 at 115,200 baud from 125 MHz has the divider 67 and 52/64, 0.01 percent off, and sends and receives through the queues of the driver; a slice with the wrap 12,499 makes 10 kHz and a new duty counts from the next wrap; 0 and 100 percent hold the pin without a spike; the safe level stands before the function of the pin."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 5.1a; 19.1.

Red test: qz::rp2040_run::the_divider_of_uart0_is_67_and_52.

Registers UARTIBRD, UARTFBRD, UARTLCR_H (written last, or the old rate stays), UARTIMSC, UARTDR with its error bits; CSR, DIV, TOP, CC of a slice. 100 percent is the compare value TOP + 1. Receive interrupt: lowest level plus the timeout.
