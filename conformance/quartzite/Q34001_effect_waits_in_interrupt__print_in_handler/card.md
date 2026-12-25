### Q34001 effect_waits_in_interrupt (print_in_handler)
Status: current. Stub (ticket ~15MD0D7, hello ticket T0): the handle parameter type `Usart<Tx>` and the tuple `let` are not built, so the case cannot run as written.

Rule: `print` is a `waits` call (19.1: it suspends while the transmit queue is full), so a handler may not call it (quartzite first programs 2: "A handler may not wait, print or allocate").

Refusing source (`refuse/src/main.qz`, header, policy, claim and split as in `conformance/quartzite/_toolchain/e2e/hello_print/hello.qz`):
```quartzite
fn on_btn(out: Usart<Tx>) inside interrupt { out.print("edge\n"); }   // waits in an interrupt context: Q34001 effect_waits_in_interrupt
board.btn.falling -> on_btn(tx) every >= 10ms budget 2us;
```

Accept: the `print` moves to a `task` and the handler sets a flag. Whether a handle-typed parameter is admitted on an arrow is a question for hello ticket T1 item 2; if it is not, this case needs another spelling and the card says so then.
