### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a signed fixed beside a decimal fixed in `+ - compare min max` is `Q25523 fixed_form_not_built` (pairing table). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, b: fixed<i16, dec: 2>) -> fixed<i32, frac: 11> { a + b }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:80`.

Fix (`accept/`): both operands signed fixed: `a + c` is `-65536..=65534` at `2^-11`.
