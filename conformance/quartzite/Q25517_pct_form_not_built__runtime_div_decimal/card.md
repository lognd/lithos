### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: decimal divided by a run-time divisor is refused without a binary-fixed workaround (N14-L790 H1). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: fixed<i64, dec: 2>, n: i64) -> fixed<i64, dec: 2> { a / n }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:61`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
