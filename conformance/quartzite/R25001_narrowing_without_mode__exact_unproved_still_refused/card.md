### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: `.exact` is the one word that needs a proof: it is refused when the interval is not proved inside, and accepted when it is (N14-L791, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i17, frac: 14>) -> fixed<i16, frac: 14> { a.to(fixed<i16, frac: 14>, .exact) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:57`.

Fix (`accept/`): the accepting source widens the integer part, so the interval is proved inside and `.exact` is accepted.
