+++
id = "01MAP4ZCXRTB8C5JH47RMAN7S1"
title = "A test reads the text that a program prints, through a terminal with its own clock"
type = "task"
category = "todo"
priority = "medium"
points = 3
parent = "01MAP4Z2F7XNMA8WYV9W5M74S4"
reporter = "logandapp"
created = "2026-12-25T08:27:14Z"
updated = "2026-12-25T08:45:37Z"
idempotency_key = "plan-1-0-V-016"
aliases = ["plan V-016"]
labels = ["1.0", "area-v", "creates:crates/quartzite/quartzite-world/src/st/usart.rs", "creates:crates/quartzite/quartzite-world/src/terminal.rs", "creates:crates/quartzite/quartzite-world/tests/usart.rs"]
scope = ["crates/quartzite/quartzite-front/src/testplan.rs", "examples/hello/hello/tests/**", "crates/quartzite/quartzite-world/src/st/usart.rs", "crates/quartzite/quartzite-world/src/terminal.rs", "crates/quartzite/quartzite-world/tests/usart.rs"]

[[links]]
kind = "blocked-by"
target = "01MAP4YVM3MVRD1KRSZX6K3BZV"

[[links]]
kind = "blocked-by"
target = "01MAP4ZA64HR47844EVV9NF48Z"

[[links]]
kind = "blocked-by"
target = "01MAP5WFN5KFQ3TKMQ0P4TMMYN"

[[acceptance]]
text = '`expect said: text(board.uart_tx, 115_200) == "hello, world\n" within 1500ms` passes in examples/hello. With the port claimed at 9600 baud it fails and prints the bytes that the terminal saw; TXE, TC and the FIFO flags follow the shift register.'
bound = false
+++

Part of: The boards of the first six programs exist as models wired from their netlists.

Rules: 28.4; 5.1a.

Red test: quartzite-world::usart::a_wrong_baud_rate_does_not_decode.

Rulings: V-Q2 (docs/spec/quartzite/1.0/RULINGS.md).

The terminal decodes the level of the net, never the data register: only so is a wrong divisor seen. hello_prints.qz counts falling edges today and passes for any text.
