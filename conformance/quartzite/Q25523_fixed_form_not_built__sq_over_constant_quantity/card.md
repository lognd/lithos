### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a plain signed fixed divided by a quantity constant is `Q25523 fixed_form_not_built` (a quantity constant divides only a quantity dividend). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>) -> fixed<i16, frac: 11> { a / 24V }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:57`.

Fix (`accept/`): divide by the exact integer and name the rational-scale result: `(a / 24).to(fixed<i16, frac: 11>, .round)` is `-1365..=1365`.
