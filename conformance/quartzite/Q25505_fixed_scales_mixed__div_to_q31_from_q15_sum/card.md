### Q25505 fixed_scales_mixed
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: `.div(n, .round, to: q31)` from a q15 sum uses the store rule (N14-L790 M5). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: [q15; 16], n: u16) -> q31 { a.sum().div(n, .round, to: q31) }
```
Expected: `Q25505 fixed_scales_mixed` at `src/main.qz:1:37`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
