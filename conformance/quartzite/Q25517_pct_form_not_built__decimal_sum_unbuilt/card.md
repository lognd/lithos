### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: decimal sums are unbuilt: price + price (i32) is refused (N14-L790 M2). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i32, dec: 2>, b: fixed<i32, dec: 2>) -> fixed<i32, dec: 2> { a + b }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:76`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
