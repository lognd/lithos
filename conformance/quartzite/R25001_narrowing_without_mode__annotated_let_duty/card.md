### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: an annotated let takes the declared type's interval; storing it to Duty needs a mode (N14-L790 M6). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f() -> Duty { let d: pct<u16> = 69%; let e: Duty = d; e }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:41`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
