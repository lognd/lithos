### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: a `.wrap` on a `.to` into a wider `sq` of the same scale is accepted with no effect; the narrowing without a word is refused (N14-L791, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: sq<3, 14>) -> sq<2, 14> { a.to(sq<2, 14>) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:35`.

Fix (`accept/`): the accepting source widens the integer part, so the interval is inside and `.wrap` is accepted and changes nothing.
