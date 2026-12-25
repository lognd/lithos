### Q43005 linear_value_used_twice (uart_used_after_split)
Status: current. Stub (ticket ~15MD0D7, hello ticket T0): the tuple `let` of `split` is not built, so the case cannot run; it stays a stub until quartzite 19.1 gains the tuple-let row (hello ticket T1) and the front reads it.

Rule: `split` consumes the `Usart<Both>` it is called on (19.1: a linear value is moved, consumed or stored exactly once). Construct under test: the claimed handle used again after `split`.

Refusing source (`refuse/src/main.qz`, header and policy as in `conformance/quartzite/_toolchain/e2e/hello_print/hello.qz`):
```quartzite
let uart = board.usart1.claim(baud: 115_200, frame: .8n1, tx_queue: 64, tx: board.pa9, rx: board.pa10);
let (tx, rx) = uart.split();
let (tx2, rx2) = uart.split();        // uart was consumed by the first split: Q43005 linear_value_used_twice
```

Accept: the second line only. Message text and `at` are owed by the writer of the code path; this card does not guess them.
