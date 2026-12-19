### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: an INT-origin rational intermediate beside an sq is refused (N14-L790). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: u16, s: sq<9, 15>) -> sq<9, 15> { (x * 3 / 4) + s }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:43`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
