### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: unary `+ - abs ~` on a decimal fixed are all `Q25523 fixed_form_not_built` (s08 unary table; `-` is neg_dec). This row: unary plus. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, dec: 2>) -> fixed<i16, dec: 2> { +a }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:53`.

Fix (`accept/`): write the decimal sum or product by a constant (`a + a`, `a * 2`); the interval is exact.
