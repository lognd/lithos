### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: `/!` (and `.divmod .mul_div .trunc_div .rem`) on a binary fixed dividend is `Q25523 fixed_form_not_built`; only `/_ /^ /~` and `.div` are built there. Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i16, frac: 11>, n: int<1..=100>) -> fixed<i16, frac: 11> { a /! n }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:74`.

Fix (`accept/`): use a built word: `a /~ n` with `n: int<1..=100>`.
