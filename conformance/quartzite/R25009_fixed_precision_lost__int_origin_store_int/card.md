### R25009 fixed_precision_lost
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: an INT-origin rational stored into an INT target loses precision (N14-L790, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: u16) -> u32 { x * 3 / 4 }
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:1:23`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
