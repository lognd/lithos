### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L664, N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: the mantissa interval of a decimal-scale value, operand, result or intermediate, must fit `u32` when `lo >= 0` (W2b): `u32 dec 2 + u32 dec 2` is `[0..=8_589_934_590]`, refused `Q25517 pct_form_not_built` (the message says decimal scale). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<u32, dec: 2>, b: fixed<u32, dec: 2>) -> fixed<u32, dec: 2> { a + b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): use 16-bit operands (the sum fits `u32`).
