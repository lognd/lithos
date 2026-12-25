### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: a `.wrap` on a `.to` into a wider signed fixed of the same scale is accepted with no effect; the narrowing without a word is refused (N14-L791, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i17, frac: 14>) -> fixed<i16, frac: 14> { a.to(fixed<i16, frac: 14>) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:57`.

Fix (`accept/`): the accepting source widens the integer part, so the interval is inside and `.wrap` is accepted and changes nothing.
