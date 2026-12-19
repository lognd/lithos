### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: a .sum() of pct values is named in the message, not 'a pct sum' (N14-L790 M7). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(a: [pct<u16>; 4]) -> pct<u16> { a.sum() }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:38`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
