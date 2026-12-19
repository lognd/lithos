### R25101 intermediate_over_64
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: an INT-origin intermediate wider than 64 bits is refused (N14-L790 H3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: u64, y: u64) -> u64 { (x * y * 3) / 5 }
```
Expected: `R25101 intermediate_over_64` at `src/main.qz:1:31`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
