### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a signed fixed beside a quantity in `+ - compare min max` is `Q25523 fixed_form_not_built` (pairing table; dimension faults stay with section 7). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, u: V<fixed<i16, frac: 11>>) -> V<fixed<i32, frac: 11>> { a + u }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:88`.

Fix (`accept/`): quantity with quantity: `u + v` follows the slot rules.
