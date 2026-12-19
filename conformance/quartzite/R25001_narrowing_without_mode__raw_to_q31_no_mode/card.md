### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: raw.to(q31) with no mode is refused; raw.to(q31, .sat) is the accepted form (N14-L790 H2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(raw: sq<9, 31>) -> q31 { raw.to(q31) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:31`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
