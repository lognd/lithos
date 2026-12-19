### R25009 fixed_precision_lost
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: a rounding word on a `.to` to a finer scale is accepted with no effect; a coarser scale with no rounding word is refused (N14-L791, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: q31) -> q15 { a.to(q15, .sat) }
```
Expected: `R25009 fixed_precision_lost` at `src/main.qz:1:23`.

Fix (`accept/`): the accepting source converts to a finer scale, where `.round` is not needed and is accepted.
