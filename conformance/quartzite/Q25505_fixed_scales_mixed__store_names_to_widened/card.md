### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: the store message names the .to(fixed<i24, frac: 15>, ..) remedy of the target type (N14-L790). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i24, frac: 15>, b: fixed<i24, frac: 15>) -> fixed<i24, frac: 15> { a * b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:82`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
