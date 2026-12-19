### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L789); the refuse/ source stays red until the checker emits this code.

Rule: a typed integer divided by a decimal fixed is `Q25523 fixed_form_not_built` (O2 precedes O7, so not `Q25304`). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(n: u16, d: fixed<u16, dec: 2>) -> u16 { n / d }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:46`.

Fix (`accept/`): an integer divides by a constant with a division word: `n /_ 3`.
