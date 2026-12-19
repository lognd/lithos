### Q25523 fixed_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: an untyped let is a non-constant BARE operand (N14-L790 M4). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(d: pct<u16>) -> pct<u16> { let k = 3; d * k }
```
Expected: `Q25523 fixed_form_not_built` at `src/main.qz:1:44`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
