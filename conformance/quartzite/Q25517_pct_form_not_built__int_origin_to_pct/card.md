### Q25517 pct_form_not_built
Status: current. Pending: written before the check is built (decision N14-L790); the refuse/ source stays red until the checker emits this code.

Rule: an INT-origin rational intermediate stored to a pct is refused (N14-L790). Layer: quartzite stage 2 (THIR, typed).

Refusing source (`refuse/src/main.qz`):
```quartzite
fn f(x: u16) -> pct<u16> { (x * 3 / 4).to(pct<u16>, .round) }
```
Expected: `Q25517 pct_form_not_built` at `src/main.qz:1:28`.

Fix (`accept/`): the accepting source states the intent with an exact form or an explicit `.to`.
