# Hello path refusals with no registered code (stubs only)
Status: current

Rows written by ticket ~15MD0D7 (hello ticket T0). Each is a refusal the print path needs that has no registered `Q` code
today: either a toolchain "not built" refusal by name (exit class 3, not a diagnostic code) or a code that hello ticket T1
mints. The ticket that writes the code or the refusal converts the row to a case, a vector or a test and removes the row.
The green program is `_toolchain/e2e/hello_print/`.

| row | expect | owner |
|---|---|---|
| `print("caf\u{e9}")` or a literal holding a byte above 0x7f | refused by name: literal not ASCII (7-bit) | T1 mints the code |
| `print` of a literal longer than `tx_queue` (65 bytes with `tx_queue: 64`) | refused by name: literal exceeds the transmit queue | T1 mints the code |
| `out.print("v {x}\n")` (`{x}` interpolation) | refused as not built, naming the interpolation | T1 names it; stays a stub |
| `let (a, b, c) = ..`, a nested tuple pattern, or a tuple `let` of non-handles | refused as not built (`UnsupportedAt`), never a silent single binding | T1 item 1, T2 |
| `split` of a non-`Usart` value, or `split` twice on one claim | refused by name; the second is `Q43005 linear_value_used_twice` (see its `__uart_used_after_split` stub) | T1 mints the first |
| tuple `let` inside a task body | refused by name (top level only in v0) | T1 item 1 |
| the `print` driver binds no vector word (facet names none) | `Q07009 hardware_absent` naming the row | T4 (code exists) |

Not a refusal, so no case: `let (tx, rx) = uart.split();` with `rx` never used. 19.1 lists "stored at top level" as a
consumption, so a top-level `let` binding is accepted and `Q43007 handle_not_given_back` does not fire (no case written;
if T1 rules that a handle bound and never used is a leak, add the stub then).
