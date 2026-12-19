### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a decimal dividend by any divisor that is not a compile-time constant is `Q25517 pct_form_not_built`, never `Q25304` (O1 precedes O2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, dec: 2>, b: fixed<i16, dec: 2>) -> fixed<i16, dec: 2> { a / b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): a decimal divides by a power-of-ten constant exactly: `a / 10` keeps the mantissa at `10^-3`.
