+++
id = "01MAP5XAADNG4T89A11XED7J2B"
title = "The serial port of an ATmega sends and receives at a rate that its divisor can meet"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:34Z"
updated = "2026-12-25T08:43:34Z"
idempotency_key = "plan-1-0-H-212"
aliases = ["plan H-212"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/avr_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-mid/src/usart.rs", "conformance/quartzite/Q06101*/**", "crates/quartzite/qz/tests/avr_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YZF1V7CWWHDCFMKQXVMN"

[[links]]
kind = "blocked-by"
target = "01MAP53ZFX0RNBK1SF4AY2VJPP"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[links]]
kind = "blocked-by"
target = "01MAP5WW254T3SM41DJFX44SZ6"

[[links]]
kind = "blocked-by"
target = "01MAP5X91YV2Z91SRXABV7B6CM"

[[acceptance]]
text = "57,600 baud at 16 MHz is divisor 34 with double speed, 0.8 percent slow, and is accepted; 115,200 is 2.1 percent fast and is Q06101 unless the claim says `baud: 115_200 +/- 2.5%`; `print`, `read` and `read_line` run on USART0 and on USART1 of the ATmega32U4; no byte is lost at 57,600 baud in the test."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 19.1; 12.x.

Red test: qz::avr_run::a_line_leaves_usart0.

Rulings: H-Q3 (docs/spec/quartzite/1.0/RULINGS.md).

Registers UCSRnA (U2X, flags cleared by a 1), UCSRnB, UCSRnC, UBRRn, UDRn. A byte comes every 174 us, the handler needs about 5. Read FE, DOR and UPE before UDR. ~YJAZGQG (V-057) prints at 115,200 baud: it has to write the tolerance.
