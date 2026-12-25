+++
id = "01MAP5XBJ87S7BNBNR99SVMN65"
title = "The converter of the RP2040 samples its inputs in turn at the asked rate, and a full queue is an error"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP5X71CFGN3M4T2GYWR6NZ5"
reporter = "logandapp"
created = "2026-12-25T08:43:35Z"
updated = "2026-12-25T08:43:35Z"
idempotency_key = "plan-1-0-H-216"
aliases = ["plan H-216"]
labels = ["1.0", "area-h", "creates:crates/quartzite/qz/tests/rp2040_run.rs"]
scope = ["crates/quartzite/quartzite-front/src/items/adc.rs", "crates/quartzite/quartzite-mid/src/adc.rs", "crates/quartzite/qz/tests/rp2040_run.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP5XAMAW46WYE76895AM0ZC"

[[links]]
kind = "blocked-by"
target = "01MAP5XAY9KYAVKBEMAE19A0DP"

[[acceptance]]
text = "`board.adc.claim(rate: 10kHz, inputs: [board.ain0, board.ain1, board.ain2])` gives a sample every 1,600 clocks of 48 MHz, the inputs in turn; a rate that the divider cannot give within its interval is refused with the nearest; the digital input of these pins is off; an overrun of the queue raises the error event of the ring."
bound = false
+++

Part of: The same words claim pins, ports and converters on an ATmega and on the RP2040.

Rules: 5.1a; 12.1.

Red test: qz::rp2040_run::three_inputs_come_in_turn_every_1600_clocks.

Registers CS (RROBIN, START_MANY), DIV, FCS, FIFO; PADS_BANK0 of GPIO26 to 29. The place in the ring names the input: a half holds a multiple of three. The error curve of the chip has steps: the data sheet gives them, they belong to the chain.
