### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: unary `+ - abs ~` on a decimal fixed is `Q25523 fixed_form_not_built`; the product by a constant `-1` is exact. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, dec: 2>) -> fixed<i32, dec: 2> { -a }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:53`.

Fix (`accept/`): write `a * -1` (the interval is reordered, the scale is unchanged).
