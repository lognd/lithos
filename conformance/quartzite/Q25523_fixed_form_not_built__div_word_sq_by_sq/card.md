### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a division word with an `sq` divisor is `Q25523 fixed_form_not_built`; the divisor of a built word is a typed integer. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, 11>, b: fixed<i16, 11>) -> fixed<i16, 11> { a /~ b }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:64`.

Fix (`accept/`): divide by a typed integer with a bounded nonzero interval: `a /~ n` with `n: int<1..=100>`.
