### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a rational-scale intermediate takes only exact constant factors and divisors, unary forms, `+ - compare min max` at an equal scale and `.to`; times a run-time signed fixed is `Q25523 fixed_form_not_built`. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, b: fixed<i16, frac: 11>) -> fixed<i32, frac: 22> { (a / 3) * b }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:82`.

Fix (`accept/`): name the intermediate first: `(a / 3).to(fixed<i16, frac: 11>, .round) * b` is `-357913941..=357924864` at `2^-22`, inside `i32`.
