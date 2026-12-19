### R25001 narrowing_without_mode
Status: current. Pending: written before the check is built (decision N14-L791); the refuse/ source stays red until the checker emits this code.

Rule: `.exact` is the one word that needs a proof: it is refused when the interval is not proved inside, and accepted when it is (N14-L791, PROVISIONAL). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: sq<3, 14>) -> sq<2, 14> { a.to(sq<2, 14>, .exact) }
```
Expected: `R25001 narrowing_without_mode` at `src/main.qz:1:35`.

Fix (`accept/`): the accepting source widens the integer part, so the interval is proved inside and `.exact` is accepted.
