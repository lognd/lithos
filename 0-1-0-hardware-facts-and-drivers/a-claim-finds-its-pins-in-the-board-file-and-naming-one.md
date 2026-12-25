+++
id = "01MAP5WHH1ZF3BMKH05M4G49PY"
title = "A claim finds its pins in the board file, and naming one again is refused"
type = "task"
category = "todo"
priority = "medium"
points = 2
parent = "01MAP4YR39PH0NQDEDX4N1TP3R"
reporter = "logandapp"
created = "2026-12-25T08:43:09Z"
updated = "2026-12-25T08:43:09Z"
idempotency_key = "plan-1-0-H-103"
aliases = ["plan H-103"]
labels = ["1.0", "area-h"]
scope = ["crates/quartzite/quartzite-front/src/items/usart.rs", "crates/quartzite/quartzite-front/src/items/spi.rs", "crates/quartzite/quartzite-front/src/items/i2c.rs", "crates/quartzite/quartzite-front/src/board/mod.rs", "crates/quartzite/quartzite-front/tests/usart.rs", "crates/quartzite/quartzite-front/tests/spi.rs", "examples/hello/**", "conformance/quartzite/Q06101*/**"]

[[links]]
kind = "blocked-by"
target = "01MAP5WECRGRM1WTHZGHH5CWW9"

[[acceptance]]
text = "`board.usart2.claim(baud: 115_200, frame: .8n1, tx_queue: 64)` uses the nets that bind `as usart2.tx` and `as usart2.rx`; `tx: board.pa2` is refused at the key and the message names the net that has the function; a function that no net has is Q07009; the report prints each pin that a claim uses."
bound = false
+++

Part of: Each driver is one record that all areas read, and a pin is what the board says it is.

Rules: 5.1a; 19.1.

Red test: quartzite-front::usart::the_pins_of_a_port_come_from_the_board.

Rulings: H-Q5 (docs/spec/quartzite/1.0/RULINGS.md).

One fact, one home: this ends the need for Q07114. items/usart.rs reads pins from arguments today; hello and the serial cases change with it. A port with one bound net gives only that half: `split` of it is refused.
