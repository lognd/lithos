### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L788); the refuse/ source stays red until the checker emits this code.

Rule: a typed `const` integer is INT for every table: `+ - compare min max` of a signed fixed with it is `Q25523 fixed_form_not_built`, while `a * n` (a compile-time constant factor) is exact. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
const n: i16 = 5;
fn f(a: fixed<i16, frac: 11>) -> fixed<i32, frac: 11> { a + n }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:2:57`.

Fix (`accept/`): state the constant as a fixed `const` (`const z: fixed<i16, frac: 11> = 5.0;`), or multiply by `n`.
