### Q43101 handle_op_wrong_typestate (print_on_rx)
Status: current. Stub (ticket ~15MD0D7, hello ticket T0): `Usart<Rx>` as a parameter type and the tuple `let` are not built.

Rule: an operation not admitted by the handle's typestate is `Q43101 handle_op_wrong_typestate` (19.1). 19.1 names `print` "on a `Usart<Tx>`" only, so `print` on a `Usart<Rx>` is an operation the typestate does not admit. Choice recorded: this code, not a name error, because the method exists on `Usart` and the typestate is what excludes it; hello ticket T1 may overrule.

Refusing source (`refuse/src/main.qz`, header, policy, claim and split as in `conformance/quartzite/_toolchain/e2e/hello_print/hello.qz`):
```quartzite
task greet(inp: Usart<Rx>) { inp.print("hello, world\n"); }   // print is not an operation of Usart<Rx>: Q43101 handle_op_wrong_typestate
run greet(rx) every 1s budget 200us;
```

Accept: `greet` takes `Usart<Tx>` and the run line passes `tx`.
