### R25101 intermediate_over_64
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: (p16 * p16) * 2 exceeds the PCTI scope (N14-L790 M3). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(p: pct<u16>, q: pct<u16>) -> pct<u16> { (p * q) * 2 }
```
Expected: `R25101 intermediate_over_64` at `src/main.qz:1:46`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
