### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a division word on a decimal fixed is `Q25517 pct_form_not_built` (decimal scale; the message says so). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, dec: 2>, n: int<1..=100>) -> fixed<i16, dec: 2> { a /~ n }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:70`.

Fix (`accept/`): a decimal divides by a power-of-ten constant exactly: `a / 10` keeps the mantissa at `10^-3`.
