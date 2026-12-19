### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: a shift on an sq is refused; the message gives the exact-form remedy (N14-L790 H2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: sq<9, 15>) -> sq<9, 15> { a << 1 }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:35`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
