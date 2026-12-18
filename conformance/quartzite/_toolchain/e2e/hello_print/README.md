# e2e/hello_print (red)
Status: current

The hello program of quartzite first programs 3, as the design means it, written before the toolchain can build
it. Files: `hello.qz` (the program), `source.toml` and `case.toml` (the from-source case form, N14-Q243),
`expect_tx_bytes.txt` (the bytes the transmit data register must receive, in order). No `trace.txt` yet.

Red today: `qz build` refuses the program (first the tuple `let`, in T2 the `Usart<Tx>` parameter, in T4 the
`print` lowering). The case turns green when the interpreter and the emulator both capture exactly the bytes in
`expect_tx_bytes.txt`. It proves bytes stored to TDR by the program under the model; it says nothing about baud,
framing, pin level or timing (N14-L526).

Refusal cases of the same path are stubs beside their codes (`Q43005 linear_value_used_twice`,
`Q34001 effect_waits_in_interrupt`, `Q43101 handle_op_wrong_typestate`, each `__<qualifier>`); the refusals
without a registered code are rows in `_pending/HELLO_T0_not_built.md`.
