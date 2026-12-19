### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: the store message names the .to(sq<9, 15>, ..) remedy of the target type (N14-L790). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: sq<9, 15>, b: sq<9, 15>) -> sq<9, 15> { a * b }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:49`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
