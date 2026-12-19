### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: `%` on a decimal fixed is `Q25517 pct_form_not_built` (O1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, dec: 2>, b: fixed<i16, dec: 2>) -> fixed<i16, dec: 2> { a % b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): write the difference or the exact constant forms: `a - b` is `-65535..=65535` at `10^-2`.
